package citeprocx

import (
	"context"
	_ "embed"
	"encoding/binary"
	"runtime"
	"sync"

	"github.com/tetratelabs/wazero"
	"github.com/tetratelabs/wazero/api"
	"github.com/tetratelabs/wazero/experimental"
)

//go:embed citeprocx.wasm
var wasm []byte

type compiled struct {
	runtime wazero.Runtime
	module  wazero.CompiledModule
}

var (
	cacheDir string
	module   = sync.OnceValues(compile)
)

// Prepare compiles the WebAssembly module, which otherwise happens when the
// package is used for the first time. If cacheDir is not empty, the machine code
// is kept there, so that the next start of the program is faster. Nobody else
// may be able to write to this directory. Prepare has no effect if the module is
// already compiled.
func Prepare(cacheDirectory string) error {
	prepare.Do(func() { cacheDir = cacheDirectory })
	_, err := module()
	return err
}

var prepare sync.Once

func compile() (compiled, error) {
	// Whoever is first decides, also without a call of Prepare.
	prepare.Do(func() {})
	ctx := experimental.WithCompilationWorkers(context.Background(), runtime.GOMAXPROCS(0))
	config := wazero.NewRuntimeConfig().WithDebugInfoEnabled(false)
	if cacheDir != "" {
		cache, err := wazero.NewCompilationCacheWithDir(cacheDir)
		if err != nil {
			return compiled{}, err
		}
		config = config.WithCompilationCache(cache)
	}
	r := wazero.NewRuntimeWithConfig(ctx, config)
	m, err := r.CompileModule(ctx, wasm)
	if err != nil {
		return compiled{}, err
	}
	return compiled{r, m}, nil
}

const scratchSize = 16 * 1024

// The first bytes of the scratch memory are places for up to four results.
const (
	result        = 0
	resultLength  = 16
	failure       = 20
	firstArgument = 24
)

type span struct{ address, size uint32 }

// An instance is the module with memory of its own. Only one goroutine at a time
// can use it.
type instance struct {
	module    api.Module
	memory    api.Memory
	functions map[string]api.Function
	scratch   uint32
	used      uint32
	// Arguments that are too large for the scratch memory.
	large []span
	// Set when a function did not return. Nobody knows the state of the memory
	// then, so all further calls do nothing.
	broken error

	// What was compiled last, because the next document often needs the same.
	style       *Style
	styleHandle uint32
	locales     []locale
}

func newInstance() (*instance, error) {
	c, err := module()
	if err != nil {
		return nil, err
	}
	config := wazero.NewModuleConfig().WithName("")
	m, err := c.runtime.InstantiateModule(context.Background(), c.module, config)
	if err != nil {
		return nil, err
	}
	i := &instance{module: m, memory: m.Memory(), functions: map[string]api.Function{}}
	if i.call("cpx_abi_version") != 2 {
		i.close()
		return nil, newError(ErrInternal, "the module does not belong to this version of the package")
	}
	i.scratch = i.call("cpx_memory_new", scratchSize)
	i.used = firstArgument
	return i, i.broken
}

func (i *instance) close() {
	// It only returns errors of functions that this module does not have.
	_ = i.module.Close(context.Background())
}

// call calls a function that cannot fail.
func (i *instance) call(name string, values ...uint32) uint32 {
	if i.broken != nil {
		return 0
	}
	function := i.functions[name]
	if function == nil {
		function = i.module.ExportedFunction(name)
		i.functions[name] = function
	}
	var stack [16]uint64
	for n, value := range values {
		stack[n] = uint64(value)
	}
	if err := function.CallWithStack(context.Background(), stack[:]); err != nil {
		i.broken = newError(ErrInternal, "out of memory or a bug: %v", err)
		return 0
	}
	return uint32(stack[0])
}

// run calls a function that takes a place for an error as its last argument.
func (i *instance) run(name string, values ...uint32) error {
	var all [12]uint32
	n := copy(all[:], values)
	all[n] = i.scratch + failure
	status := i.call(name, all[:n+1]...)
	if i.broken != nil {
		return i.broken
	}
	if status == 0 {
		return nil
	}
	handle := i.read(failure)
	err := &Error{Kind: ErrInternal, Offset: -1}
	err.Message = i.text("cpx_error_message", handle)
	if i.call("cpx_error_offset", handle, i.scratch+resultLength) != 0 {
		err.Offset = int(i.read(resultLength))
	}
	i.call("cpx_error_free", handle)
	switch status {
	case 1:
		err.Kind = ErrSyntax
	case 2:
		err.Kind = ErrInvalid
	case 3:
		err.Kind = ErrLimit
	case 4:
		err.Kind = ErrArgument
	}
	return err
}

// make calls a function that makes a handle.
func (i *instance) make(name string, values ...uint32) (uint32, error) {
	var all [12]uint32
	n := copy(all[:], values)
	all[n] = i.scratch + result
	if err := i.run(name, all[:n+1]...); err != nil {
		return 0, err
	}
	return i.read(result), nil
}

func (i *instance) read(place uint32) uint32 {
	value, _ := i.memory.ReadUint32Le(i.scratch + place)
	return value
}

// reserve finds memory for an argument, which release frees.
func (i *instance) reserve(size int) uint32 {
	if size <= int(scratchSize-i.used) {
		address := i.scratch + i.used
		// Numbers must stand at multiples of four.
		i.used += (uint32(size) + 3) &^ 3
		return address
	}
	if uint64(size) > 1<<31 {
		i.broken = newError(ErrInternal, "%d bytes do not fit into the memory", size)
		return 0
	}
	address := i.call("cpx_memory_new", uint32(size))
	if address == 0 {
		if i.broken == nil {
			i.broken = newError(ErrInternal, "there is no memory for %d bytes", size)
		}
		return 0
	}
	i.large = append(i.large, span{address, uint32(size)})
	return address
}

// release frees the arguments of the calls before.
func (i *instance) release() {
	i.used = firstArgument
	for _, s := range i.large {
		i.call("cpx_memory_free", s.address, s.size)
	}
	i.large = i.large[:0]
}

// pass copies text or bytes and returns two arguments.
func pass[T string | []byte](i *instance, data T) (address, length uint32) {
	if len(data) == 0 {
		return 0, 0
	}
	address = i.reserve(len(data))
	if i.broken != nil {
		return 0, 0
	}
	switch data := any(data).(type) {
	case string:
		i.memory.WriteString(address, data)
	case []byte:
		i.memory.Write(address, data)
	}
	return address, uint32(len(data))
}

// passNumbers copies numbers, for example handles.
func (i *instance) passNumbers(numbers []uint32) (address, count uint32) {
	raw := make([]byte, 0, len(numbers)*4)
	for _, number := range numbers {
		raw = binary.LittleEndian.AppendUint32(raw, number)
	}
	address, _ = pass(i, raw)
	return address, uint32(len(numbers))
}

func (i *instance) decode(address, length uint32) string {
	view, _ := i.memory.Read(address, length)
	return string(view)
}

// text copies a text that belongs to a handle.
func (i *instance) text(name string, values ...uint32) string {
	var all [4]uint32
	n := copy(all[:], values)
	all[n] = i.scratch + resultLength
	address := i.call(name, all[:n+1]...)
	if address == 0 {
		return ""
	}
	return i.decode(address, i.read(resultLength))
}

func (i *instance) numbers(address, count uint32) []uint32 {
	if i.broken != nil {
		return nil
	}
	view, _ := i.memory.Read(address, count*4)
	numbers := make([]uint32, len(view)/4)
	for n := range numbers {
		numbers[n] = binary.LittleEndian.Uint32(view[n*4:])
	}
	return numbers
}

// texts copies all texts of a list. They share one piece of memory.
func (i *instance) texts(list uint32) []string {
	count := i.call("cpx_texts_count", list)
	ends := i.numbers(i.call("cpx_texts_offsets", list), count+1)
	data := i.call("cpx_texts_data", list, 0)
	if i.broken != nil {
		return nil
	}
	all := i.decode(data, ends[count])
	texts := make([]string, count)
	for n := range texts {
		texts[n] = all[ends[n]:ends[n+1]]
	}
	return texts
}

// take copies all texts of a new list and frees it.
func (i *instance) take(list uint32) []string {
	texts := i.texts(list)
	i.call("cpx_texts_free", list)
	return texts
}

// lists calls a function that makes several lists of texts, up to four.
func (i *instance) lists(count int, name string, values ...uint32) ([][]string, error) {
	places := []uint32{result, result + 4, result + 8, result + 12}[:count]
	for _, place := range places {
		values = append(values, i.scratch+place)
	}
	if err := i.run(name, values...); err != nil {
		return nil, err
	}
	handles := make([]uint32, count)
	for n, place := range places {
		handles[n] = i.read(place)
	}
	lists := make([][]string, count)
	for n, handle := range handles {
		lists[n] = i.take(handle)
	}
	return lists, i.broken
}

// Memory of an instance never shrinks. Larger ones are not kept.
const largestIdle = 16 << 20

// Instances that no document uses, the last used one at the end.
var idle struct {
	sync.Mutex
	instances []*instance
}

// acquire returns an instance, preferably one that knows the style.
func acquire(style *Style) (*instance, error) {
	idle.Lock()
	defer idle.Unlock()
	take := func(n int) *instance {
		i := idle.instances[n]
		idle.instances = append(idle.instances[:n], idle.instances[n+1:]...)
		return i
	}
	for n := len(idle.instances) - 1; n >= 0; n-- {
		if style == nil || idle.instances[n].style == style {
			return take(n), nil
		}
	}
	if len(idle.instances) >= runtime.GOMAXPROCS(0) {
		return take(0), nil
	}
	return newInstance()
}

// giveBack keeps an instance for the next document or closes it.
func giveBack(i *instance) {
	i.release()
	if i.broken != nil || i.memory.Size() > largestIdle {
		i.close()
		return
	}
	idle.Lock()
	defer idle.Unlock()
	idle.instances = append(idle.instances, i)
	if len(idle.instances) > runtime.GOMAXPROCS(0) {
		idle.instances[0].close()
		idle.instances = append(idle.instances[:0], idle.instances[1:]...)
	}
}

// with runs something with an instance for a short time.
func with[T any](style *Style, body func(*instance) (T, error)) (T, error) {
	i, err := acquire(style)
	if err != nil {
		var none T
		return none, err
	}
	defer giveBack(i)
	value, err := body(i)
	if err == nil {
		err = i.broken
	}
	return value, err
}

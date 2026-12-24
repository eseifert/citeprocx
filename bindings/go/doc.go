// Package citeprocx is a processor for the Citation Style Language (CSL). It
// turns references in CSL-JSON and a citation style into citations and
// bibliographies, for whole documents and while somebody is writing.
//
// The processor is a WebAssembly module that a runtime in pure Go executes, so
// programs need no C compiler and have no access to memory outside of it. The
// module is compiled to machine code when it is used for the first time, which
// takes a noticeable moment. See [Prepare].
//
// Styles, locales and references can be untrusted. Broken input gives an [Error],
// and [Limits] bound the work that it causes.
package citeprocx

//go:generate ../build-wasm.sh

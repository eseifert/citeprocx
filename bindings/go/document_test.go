package citeprocx

// What is special about this package. The texts are tested by the cases.

import (
	"errors"
	"io/fs"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"
	"testing/fstest"
	"time"
)

func start(t testing.TB) *Document {
	t.Helper()
	d := must[*Document](t)(NewDocument(
		parse(t, "author-date.csl"), WithLocales(files), WithFormat(Plain)))
	t.Cleanup(func() { d.Close() })
	if err := d.AddJSON(file(t, "references.json")); err != nil {
		t.Fatal(err)
	}
	return d
}

func TestErrors(t *testing.T) {
	_, err := NewDocument(parse(t, "dependent.csl"), WithLocales(files))
	expect(t, err, ErrArgument, "only names its parent")
	style := parse(t, "author-date.csl")
	_, err = NewDocument(style)
	expect(t, err, ErrInvalid, "en-US")
	_, err = NewDocument(style, WithLocales(fstest.MapFS{}))
	expect(t, err, ErrInvalid, "en-US")
	_, err = NewDocument(style, WithLocales(files), WithFormat(99))
	expect(t, err, ErrArgument, "format")

	d := start(t)
	expect(t, d.Append(Cited("unknown")), ErrInvalid, "unknown")
	expect(t, d.Append(Cited("\xff")), ErrArgument, "UTF-8")
	expect(t, d.Insert(1, Cited("doe")), ErrArgument, "no citation 1")
	expect(t, d.Remove(-1), ErrArgument, "no citation -1")
	d.Close()
	d.Close()
	expect(t, d.Append(Cited("doe")), ErrArgument, "closed")
}

type noAccess struct{}

func (noAccess) Open(name string) (fs.File, error) {
	return nil, &fs.PathError{Op: "open", Path: name, Err: fs.ErrPermission}
}

func TestErrorsOfFileSystem(t *testing.T) {
	_, err := NewDocument(parse(t, "author-date.csl"), WithLocales(noAccess{}))
	if !errors.Is(err, fs.ErrPermission) {
		t.Errorf("got %v", err)
	}
}

func TestLinksAndLabels(t *testing.T) {
	// An entry that has blocks of its own has no left margin.
	xml := strings.Replace(string(file(t, "numeric.csl")), ` display="block"`, "", 1)
	style := must[*Style](t)(ParseStyle([]byte(xml)))
	references := []Reference{
		{ID: "a", Type: "book", Title: "a", DOI: "10.1/a"},
		{ID: "b", Type: "book", Title: "b", DOI: "10.1/b"},
	}
	for _, target := range []string{"", "https://doi.org/10.1/b"} {
		options := []DocumentOption{WithLocales(files), WithFormat(Runs)}
		if target != "" {
			options = append(options, WithLinks())
		}
		entries := must[[]Entry](t)(RenderBibliography(style, references, options...))
		if entries[0].Label != "[1]" || entries[1].Label != "[2]" {
			t.Errorf("got the labels %q and %q", entries[0].Label, entries[1].Label)
		}
		d := must[*Document](t)(NewDocument(style, options...))
		each := must[[]Rendered](t)(d.RenderEach(references...))
		d.Close()
		for _, text := range []string{entries[1].Text, each[1].Text} {
			runs := must[[]Run](t)(ParseRuns(text))
			n := slices.IndexFunc(runs, func(r Run) bool { return r.Text == "10.1/b" })
			if n < 0 || runs[n].Link != target {
				t.Errorf("got %+v, want the link %q", runs, target)
			}
		}
	}
}

func TestRenderEach(t *testing.T) {
	d := start(t)
	d.Append(Cited("doe"))
	references := file(t, "references.json")
	each := must[[]Rendered](t)(d.RenderEachJSON(references))
	// Two works by Doe from 2020 need no letters if they stand alone.
	want := Rendered{Citation: "(Doe 2020)", Text: "Doe, Jane. 2020. On Citations."}
	if each[0] != want || each[1].Citation != "(Doe 2020)" {
		t.Errorf("got %+v", each[:2])
	}
	if each := must[[]Rendered](t)(d.RenderEach()); len(each) != 0 {
		t.Errorf("got %+v", each)
	}
	// The edit from above still waits for its update.
	_, err := d.Citation(0)
	expect(t, err, ErrPending, "Update")
	must[*Changes](t)(d.Update())
	must[[]Rendered](t)(d.RenderEachJSON(references))
	if entries := must[[]Entry](t)(d.Bibliography()); len(entries) != 1 {
		t.Errorf("got %+v", entries)
	}
	_, err = d.RenderEachJSON([]byte("["))
	expect(t, err, ErrSyntax, "")
}

func TestPendingEdits(t *testing.T) {
	d := start(t)
	_, err := d.Bibliography()
	expect(t, err, ErrPending, "Update")
	must[*Changes](t)(d.Update())
	d.Append(Cited("doe"))
	_, err = d.Citation(0)
	expect(t, err, ErrPending, "Update")
	_, err = d.Render(Cited("doe"))
	expect(t, err, ErrPending, "Update")
	changes := must[*Changes](t)(d.Update())
	if !slices.Equal(changes.Citations, []Change{{0, "(Doe 2020)"}}) || !changes.Order {
		t.Errorf("got %v", changes)
	}
	// An edit that fails changes nothing.
	expect(t, d.Append(Cited("unknown")), ErrInvalid, "")
	if text := must[string](t)(d.Citation(0)); text != "(Doe 2020)" {
		t.Errorf("got %q", text)
	}
	d.Append(Citation{Cites: []Cite{{ID: "doe", Suffix: strings.Repeat("x", 10_000_000)}}})
	_, err = d.Update()
	expect(t, err, ErrLimit, "")
	_, err = d.Citation(0)
	expect(t, err, ErrPending, "Update")
}

func TestTypedReferences(t *testing.T) {
	entries := must[[]Entry](t)(RenderBibliography(parse(t, "author-date.csl"), []Reference{
		{
			ID: "a", Type: "book", Title: "A Book", Issued: On(2020, 5),
			Author: []Name{{Family: "Beethoven", Given: "Ludwig", DroppingParticle: "van"}},
		},
		{ID: "b", Type: "report", Title: "A Report", Author: []Name{{Literal: "An Institute"}}},
	}, WithLocales(files), WithFormat(Plain)))
	none := must[[]Entry](t)(RenderBibliography(parse(t, "author-date.csl"), nil, WithLocales(files)))
	if len(none) != 0 {
		t.Errorf("got %q", none)
	}
	want := []Entry{
		{ID: "b", Text: "An Institute. A Report."},
		{ID: "a", Text: "Beethoven, Ludwig van. 2020. A Book."},
	}
	if !slices.Equal(entries, want) {
		t.Errorf("got %q", entries)
	}
	limits := WithLimits(Limits{References: 2})
	_, err := RenderBibliographyJSON(parse(t, "author-date.csl"), file(t, "references.json"),
		WithLocales(files), limits)
	expect(t, err, ErrLimit, "")
}

func TestStyleWithOtherLocales(t *testing.T) {
	// An instance must not mix up what documents before left in it.
	style := parse(t, "author-date.csl")
	english, german := file(t, "locales-en-US.xml"), file(t, "locales-de-DE.xml")
	for _, test := range []struct {
		xml  []byte
		want string
	}{{english, "(A Name, p. 3)"}, {german, "(A Name, 3)"}, {english, "(A Name, p. 3)"}} {
		locales := fstest.MapFS{"locales-en-US.xml": {Data: test.xml}}
		d := must[*Document](t)(NewDocument(style, WithLocales(locales), WithFormat(Plain)))
		d.AddReferences(Reference{ID: "a", Author: []Name{{Literal: "A Name"}}})
		d.Append(Citation{Cites: []Cite{{ID: "a", Locator: "3"}}})
		must[*Changes](t)(d.Update())
		if got := must[string](t)(d.Citation(0)); got != test.want {
			t.Errorf("got %q, want %q", got, test.want)
		}
		d.Close()
	}
}

func TestManyGoroutines(t *testing.T) {
	names := []string{"author-date.csl", "notes.csl", "numeric.csl"}
	styles := []*Style{parse(t, names[0]), parse(t, names[1]), parse(t, names[2])}
	references := file(t, "references.json")
	render := func(style *Style) string {
		entries, err := RenderBibliographyJSON(style, references, WithLocales(files))
		if err != nil {
			t.Error(err)
		}
		var all strings.Builder
		for _, entry := range entries {
			all.WriteString(entry.Text)
		}
		return all.String()
	}
	want := []string{render(styles[0]), render(styles[1]), render(styles[2])}
	shared := start(t)
	var group sync.WaitGroup
	for n := range 40 {
		group.Go(func() {
			for m := range 10 {
				if got := render(styles[(n+m)%3]); got != want[(n+m)%3] {
					t.Errorf("got %q", got)
				}
				if err := shared.Append(Cited("doe")); err != nil {
					t.Error(err)
				}
				shared.Update()
			}
		})
	}
	group.Wait()
	if shared.Len() != 400 {
		t.Errorf("got %d citations", shared.Len())
	}
	idle.Lock()
	defer idle.Unlock()
	if len(idle.instances) > runtime.GOMAXPROCS(0) {
		t.Errorf("%d instances are idle", len(idle.instances))
	}
}

func TestFailureOfInstance(t *testing.T) {
	d := start(t)
	// An address outside of the memory stands for a bug.
	d.instance.call("cpx_texts_count", 0xffff_fff0)
	_, err := d.Update()
	expect(t, err, ErrInternal, "")
	expect(t, d.Append(Cited("doe")), ErrInternal, "")
	d.Close()
	if _, err := start(t).Update(); err != nil {
		t.Error(err)
	}
}

func heap() uint64 {
	runtime.GC()
	// Cleanups run some time later.
	time.Sleep(20 * time.Millisecond)
	runtime.GC()
	var stats runtime.MemStats
	runtime.ReadMemStats(&stats)
	return stats.HeapAlloc
}

func TestForgottenDocuments(t *testing.T) {
	style := parse(t, "author-date.csl")
	forget := func() {
		for range 50 {
			must[*Document](t)(NewDocument(style, WithLocales(files)))
		}
	}
	forget()
	before := heap()
	forget()
	forget()
	if after := heap(); after > before+20_000_000 {
		t.Errorf("%d bytes more", after-before)
	}
}

func BenchmarkBibliography(b *testing.B) {
	style := parse(b, "author-date.csl")
	references := file(b, "references.json")
	b.ReportAllocs()
	for b.Loop() {
		_, err := RenderBibliographyJSON(style, references, WithLocales(files))
		if err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkEdit(b *testing.B) {
	d := start(b)
	for range 1000 {
		d.Append(Cited("doe"))
	}
	d.Update()
	b.ReportAllocs()
	for b.Loop() {
		d.Replace(500, Citation{Cites: []Cite{{ID: "mueller", Locator: "3"}}})
		if _, err := d.Update(); err != nil {
			b.Fatal(err)
		}
	}
}

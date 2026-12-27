package citeprocx

// Runs the cases that all packages have in common.

import (
	"bytes"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"
	"testing/fstest"
)

type styleOfCase struct {
	Style   string
	Modules map[string]string
	Locales []string
	Lang    string
}

type step struct {
	styleOfCase
	Do         string
	References json.RawMessage
	ID         string
	IDs        []string
	Index      int
	From, To   int
	Note       uint32
	Citation   anyCitation
	Expect     json.RawMessage
}

type sharedCase struct {
	styleOfCase
	References    string
	Format        string
	Links         bool
	Limits        map[string]uint32
	Languages     *languagesOfCase
	Abbreviations Abbreviations
	Steps         []step
	Citations     []string
	Bibliography  [][3]string
	Runs          [][][3]any
}

// anyCitation reads all forms that a citation has in the cases.
type anyCitation Citation

func (c *anyCitation) UnmarshalJSON(raw []byte) error {
	var id string
	if json.Unmarshal(raw, &id) == nil {
		*c = anyCitation(Cited(id))
		return nil
	}
	if raw[0] == '{' && !bytes.Contains(raw, []byte(`"cites"`)) {
		raw = slices.Concat([]byte{'['}, raw, []byte{']'})
	}
	if raw[0] == '[' {
		raw = slices.Concat([]byte(`{"cites":`), raw, []byte{'}'})
	}
	var parts struct {
		Cites []json.RawMessage
		Note  uint32
	}
	if err := json.Unmarshal(raw, &parts); err != nil {
		return err
	}
	c.Note = parts.Note
	for _, part := range parts.Cites {
		cite := Cite{}
		if json.Unmarshal(part, &cite.ID) != nil {
			if err := json.Unmarshal(part, &cite); err != nil {
				return err
			}
		}
		c.Cites = append(c.Cites, cite)
	}
	return nil
}

type versionsOfCase struct {
	Main                                   string
	Original, Transliteration, Translation *[2]string
}

type languagesOfCase struct {
	Transliterations, Translations, Sorting                     []string
	Persons, Institutions, Titles, Journals, Publishers, Places versionsOfCase
}

func (l *languagesOfCase) languages() Languages {
	versions := func(v versionsOfCase) Versions {
		around := func(texts *[2]string) *Around {
			if texts == nil {
				return nil
			}
			return &Around{texts[0], texts[1]}
		}
		main := max(0, slices.Index([]string{"original", "transliteration", "translation"}, v.Main))
		return Versions{
			Version(main), around(v.Original), around(v.Transliteration), around(v.Translation),
		}
	}
	return Languages{
		l.Transliterations, l.Translations, l.Sorting,
		versions(l.Persons), versions(l.Institutions), versions(l.Titles),
		versions(l.Journals), versions(l.Publishers), versions(l.Places),
	}
}

func (c *styleOfCase) load(t *testing.T, references []byte, limits Limits) (*Style, []DocumentOption) {
	style := must[*Style](t)(ParseStyle(file(t, c.Style), WithLimits(limits)))
	modules := map[string][]byte{}
	for _, name := range must[[]string](t)(style.Modules(references, c.Lang)) {
		if path, ok := c.Modules[name]; ok {
			modules[name] = file(t, path)
		}
	}
	locales := fstest.MapFS{}
	for _, name := range c.Locales {
		locales[name] = &fstest.MapFile{Data: file(t, name)}
	}
	style = must[*Style](t)(style.WithModules(modules))
	return style, []DocumentOption{WithLocales(locales), WithLang(c.Lang)}
}

func changesOf(changes *Changes) any {
	pairs := func(changes []Change) [][2]any {
		pairs := make([][2]any, len(changes))
		for n, change := range changes {
			pairs[n] = [2]any{change.Index, change.Text}
		}
		return pairs
	}
	return map[string]any{
		"citations": pairs(changes.Citations),
		"entries":   pairs(changes.Entries),
		"order":     changes.Order,
	}
}

func (s *step) act(t *testing.T, d *Document, references []byte, limits Limits) (any, error) {
	citation := Citation(s.Citation)
	switch s.Do {
	case "add_references":
		return nil, d.AddJSON(s.References)
	case "remove_reference":
		return nil, d.RemoveReference(s.ID)
	case "set_uncited":
		return nil, d.SetUncited(s.IDs...)
	case "append":
		return nil, d.Append(citation)
	case "insert":
		return nil, d.Insert(s.Index, citation)
	case "replace":
		return nil, d.Replace(s.Index, citation)
	case "remove":
		return nil, d.Remove(s.Index)
	case "move":
		return nil, d.Move(s.From, s.To)
	case "set_note":
		return nil, d.SetNote(s.Index, s.Note)
	case "set_style":
		style, options := s.load(t, references, limits)
		return nil, d.SetStyle(style, options...)
	case "render":
		text, err := d.Render(citation)
		return map[string]any{"text": text}, err
	case "render_each":
		each, err := d.RenderEachJSON(s.References)
		texts := make([]any, len(each))
		for n, r := range each {
			texts[n] = [3]string{r.Citation, r.Text, r.Label}
			if r.Err != nil {
				texts[n] = map[string]string{"error": errors.Unwrap(r.Err).Error()}
			}
		}
		return map[string]any{"each": texts}, err
	case "update":
		changes, err := d.Update()
		if err != nil {
			return nil, err
		}
		return changesOf(changes), nil
	}
	t.Fatalf("unknown step %s", s.Do)
	return nil, nil
}

// same compares two values as JSON.
func same(t *testing.T, got any, want json.RawMessage) {
	t.Helper()
	var a, b any
	raw := must[[]byte](t)(json.Marshal(got))
	if err := json.Unmarshal(raw, &a); err != nil {
		t.Fatal(err)
	}
	if len(want) > 0 {
		if err := json.Unmarshal(want, &b); err != nil {
			t.Fatal(err)
		}
	}
	if !reflect.DeepEqual(a, b) {
		t.Errorf("got  %s\nwant %s", raw, want)
	}
}

var looks = []string{
	"italic", "oblique", "bold", "light", "small_caps", "underline", "superscript", "subscript",
	"starts_part", "paragraph", "left_margin", "right_inline", "indent",
}

func runsOf(t *testing.T, text string) [][3]any {
	runs := [][3]any{}
	for _, run := range must[[]Run](t)(ParseRuns(text)) {
		names := []any{}
		for bit, name := range looks {
			if run.Look&(1<<bit) != 0 {
				names = append(names, name)
			}
		}
		runs = append(runs, [3]any{run.Text, names, run.Link})
	}
	return runs
}

func TestCases(t *testing.T) {
	paths, _ := filepath.Glob("../cases/*.json")
	if len(paths) == 0 {
		t.Fatal("there are no cases")
	}
	for _, path := range paths {
		t.Run(strings.TrimSuffix(filepath.Base(path), ".json"), func(t *testing.T) {
			t.Parallel()
			var c sharedCase
			if err := json.Unmarshal(must[[]byte](t)(os.ReadFile(path)), &c); err != nil {
				t.Fatal(err)
			}
			c.run(t)
		})
	}
}

func (c *sharedCase) run(t *testing.T) {
	limits := Limits{
		OutputBytes:   c.Limits["output_bytes"],
		DocumentBytes: c.Limits["document_bytes"],
		RenderSteps:   c.Limits["render_steps"],
	}
	references := file(t, c.References)
	formats := []string{
		"html", "plain", "latex", "typst", "rtf", "markdown", "restructuredtext", "runs",
	}
	format := Format(max(0, slices.Index(formats, c.Format)))
	style, options := c.load(t, references, limits)
	options = append(options, WithFormat(format), WithLimits(limits))
	if c.Links {
		options = append(options, WithLinks())
	}
	d := must[*Document](t)(NewDocument(style, options...))
	defer d.Close()
	check := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	check(d.AddJSON(references))
	if c.Languages != nil {
		check(d.SetLanguages(c.Languages.languages()))
	}
	if c.Abbreviations != nil {
		check(d.SetAbbreviations(c.Abbreviations))
	}
	for _, s := range c.Steps {
		answer, err := s.act(t, d, references, limits)
		if err != nil {
			var known *Error
			if !errors.As(err, &known) {
				t.Fatal(err)
			}
			answer = map[string]any{"error": known.Kind.Error()}
		}
		same(t, answer, s.Expect)
	}
	citations := must[[]string](t)(d.Citations())
	if !slices.Equal(citations, c.Citations) {
		t.Errorf("got  %q\nwant %q", citations, c.Citations)
	}
	entries := [][3]string{}
	texts := citations
	for _, entry := range must[[]Entry](t)(d.Bibliography()) {
		entries = append(entries, [3]string{entry.ID, entry.Text, entry.Label})
		texts = append(texts, entry.Text)
	}
	if !slices.Equal(entries, c.Bibliography) {
		t.Errorf("got  %q\nwant %q", entries, c.Bibliography)
	}
	if c.Runs != nil {
		all := [][][3]any{}
		for _, text := range texts {
			all = append(all, runsOf(t, text))
		}
		if !reflect.DeepEqual(all, c.Runs) {
			t.Errorf("got  %q\nwant %q", all, c.Runs)
		}
	}
}

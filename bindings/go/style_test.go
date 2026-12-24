package citeprocx

import (
	"bytes"
	"errors"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func file(t testing.TB, name string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join("../cases/files", name))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

func must[T any](t testing.TB) func(T, error) T {
	return func(value T, err error) T {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return value
	}
}

var files = os.DirFS("../cases/files")

func parse(t testing.TB, name string) *Style {
	t.Helper()
	return must[*Style](t)(ParseStyle(file(t, name)))
}

func expect(t *testing.T, err, kind error, text string) {
	t.Helper()
	var known *Error
	if !errors.Is(err, kind) || !errors.As(err, &known) || !strings.Contains(err.Error(), text) {
		t.Errorf("got %v, want %v with %q", err, kind, text)
	}
}

func TestLayoutOfTheBibliography(t *testing.T) {
	check := func(xml []byte, indent bool, entry, line int, align SecondFieldAlign) {
		t.Helper()
		s := must[*Style](t)(ParseStyle(xml))
		if s.HangingIndent() != indent || s.EntrySpacing() != entry ||
			s.LineSpacing() != line || s.SecondFieldAlign() != align {
			t.Errorf("got %v %v %v %v", s.HangingIndent(), s.EntrySpacing(), s.LineSpacing(),
				s.SecondFieldAlign())
		}
	}
	check(file(t, "author-date.csl"), true, 1, 1, NotAligned)
	numeric := file(t, "numeric.csl")
	check(numeric, false, 1, 1, Flush)
	check(bytes.Replace(numeric, []byte(`"flush"`),
		[]byte(`"margin" entry-spacing="0" line-spacing="2"`), 1), false, 0, 2, Margin)
}

func TestStyle(t *testing.T) {
	style := parse(t, "author-date.csl")
	texts := []string{style.ID(), style.Title(), style.Parent(), style.DefaultLocale()}
	want := []string{"http://example.org/styles/author-date", "Author and date", "", "en-US"}
	if !slices.Equal(texts, want) || !style.HasBibliography() || style.UsesNotes() {
		t.Errorf("got %q", texts)
	}
	langs := must[[]string](t)(style.Locales("de-AT"))
	if !slices.Equal(langs, []string{"de-AT", "de-DE", "en-US"}) || len(style.Warnings()) != 0 {
		t.Errorf("got %q", langs)
	}
	dependent := parse(t, "dependent.csl")
	if dependent.Parent() != style.ID() || len(dependent.Warnings()) != 0 {
		t.Errorf("got %q", dependent.Parent())
	}
	_, err := dependent.Locales("")
	expect(t, err, ErrArgument, "only names its parent")
}

func TestBrokenStyles(t *testing.T) {
	_, err := ParseStyle([]byte("<style"))
	expect(t, err, ErrSyntax, "(byte ")
	_, err = ParseStyle(nil)
	expect(t, err, ErrSyntax, "")
	_, err = ParseStyle(file(t, "notes.csl"), WithLimits(Limits{XMLBytes: 10}))
	expect(t, err, ErrLimit, "")
	_, err = parse(t, "legal.csl").WithModules(map[string][]byte{"juris-us": []byte("<")})
	expect(t, err, ErrSyntax, "")
}

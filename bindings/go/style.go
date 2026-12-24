package citeprocx

import (
	"bytes"
	"errors"
	"io/fs"
	"maps"
	"slices"
	"strings"
)

// A Style is a compiled style. It never changes, so any number of documents and
// goroutines can use it. Compile a style once and keep it.
type Style struct {
	xml     []byte
	modules []styleModule
	limits  Limits

	id, title, parent, defaultLocale string
	usesNotes, hasBibliography       bool
	hangingIndent                    bool
	entrySpacing, lineSpacing        int
	secondFieldAlign                 SecondFieldAlign
	warnings                         []string
}

// A SecondFieldAlign tells where the first field of a bibliography entry stands,
// such as its number.
type SecondFieldAlign int

const (
	// NotAligned means that the first field does not stand apart.
	NotAligned SecondFieldAlign = iota
	// Flush puts it at the margin of the text and aligns the rest next to it.
	Flush
	// Margin puts it into the margin. The rest starts at the margin of the text.
	Margin
)

type styleModule struct {
	name string
	xml  []byte
}

// ParseStyle reads and compiles a style file.
//
// Many styles for single journals only name another style. For them,
// [Style.Parent] is the address of the one to load instead.
func ParseStyle(xml []byte, options ...StyleOption) (*Style, error) {
	style := &Style{xml: bytes.Clone(xml)}
	for _, option := range options {
		option.applyToStyle(style)
	}
	return style.check()
}

// check compiles the style and reads what it says about itself.
func (s *Style) check() (*Style, error) {
	return with(s, func(i *instance) (*Style, error) {
		handle, err := i.compile(s)
		if err != nil {
			return nil, err
		}
		s.id = i.text("cpx_style_id", handle)
		s.title = i.text("cpx_style_title", handle)
		s.parent = i.text("cpx_style_parent", handle)
		s.defaultLocale = i.text("cpx_style_default_locale", handle)
		s.usesNotes = i.call("cpx_style_uses_notes", handle) != 0
		s.hasBibliography = i.call("cpx_style_has_bibliography", handle) != 0
		s.hangingIndent = i.call("cpx_style_hanging_indent", handle) != 0
		s.entrySpacing = int(i.call("cpx_style_entry_spacing", handle))
		s.lineSpacing = int(i.call("cpx_style_line_spacing", handle))
		s.secondFieldAlign = SecondFieldAlign(i.call("cpx_style_second_field_align", handle))
		warnings, err := i.make("cpx_style_warnings", handle)
		if err != nil {
			return nil, err
		}
		s.warnings = i.take(warnings)
		return s, nil
	})
}

// compile returns the handle of a style, which belongs to the instance.
func (i *instance) compile(s *Style) (uint32, error) {
	if i.style == s {
		return i.styleHandle, nil
	}
	defer i.release()
	limits, err := i.limits(s.limits)
	if err != nil {
		return 0, err
	}
	defer i.call("cpx_limits_free", limits)
	xml, length := pass(i, s.xml)
	handle, err := i.make("cpx_style_parse", xml, length, limits)
	if err != nil {
		return 0, err
	}
	for _, m := range s.modules {
		name, nameLength := pass(i, m.name)
		xml, length := pass(i, m.xml)
		err := i.run("cpx_style_add_module", handle, name, nameLength, xml, length, limits)
		if err != nil {
			i.call("cpx_style_free", handle)
			return 0, err
		}
		i.release()
	}
	i.call("cpx_style_free", i.styleHandle)
	i.style, i.styleHandle = s, handle
	return handle, i.broken
}

// ID returns the identifier, usually an address.
func (s *Style) ID() string { return s.id }

// Title returns the name for a list of styles.
func (s *Style) Title() string { return s.title }

// Parent returns the identifier of the style to use instead of this one, or an
// empty string.
func (s *Style) Parent() string { return s.parent }

// DefaultLocale returns the language that the style is meant for, or an empty
// string. If a style only names its parent, pass this language to the document.
func (s *Style) DefaultLocale() string { return s.defaultLocale }

// UsesNotes tells whether citations belong into footnotes or endnotes.
func (s *Style) UsesNotes() bool { return s.usesNotes }

// HasBibliography tells whether the style has a bibliography.
func (s *Style) HasBibliography() bool { return s.hasBibliography }

// HangingIndent tells whether all lines of a bibliography entry but the first are
// indented. The application lays out the entries, so it has to do this, and also
// what the next three methods tell.
func (s *Style) HangingIndent() bool { return s.hangingIndent }

// EntrySpacing returns the space between two entries, as a multiple of the height
// of a line.
func (s *Style) EntrySpacing() int { return s.entrySpacing }

// LineSpacing returns the distance of the lines, as a multiple of the height of a
// line.
func (s *Style) LineSpacing() int { return s.lineSpacing }

// SecondFieldAlign tells whether the first field of an entry stands apart, and how.
func (s *Style) SecondFieldAlign() SecondFieldAlign { return s.secondFieldAlign }

// Warnings returns problems that do not keep the style from working.
func (s *Style) Warnings() []string { return slices.Clone(s.warnings) }

// Locales returns the languages of the locale files that a document needs, the
// most important one first. If a file is missing, its terms come from the next
// one. The codes are safe to use in file names. An empty lang means the language
// of the style.
//
// [WithLocales] does this by itself.
func (s *Style) Locales(lang string) ([]string, error) {
	return with(s, func(i *instance) ([]string, error) {
		handle, err := i.compile(s)
		if err != nil {
			return nil, err
		}
		return i.localesOf(handle, lang)
	})
}

func (i *instance) localesOf(style uint32, lang string) ([]string, error) {
	text, length := pass(i, lang)
	list, err := i.make("cpx_style_locales", style, text, length)
	if err != nil {
		return nil, err
	}
	return i.take(list), nil
}

// Modules is for CSL-M. It returns the names of modules that could hold rules for
// these references in CSL-JSON. Load those that exist, add them with
// [Style.WithModules], and ask again, because a module can refer to another one.
func (s *Style) Modules(references []byte, lang string) ([]string, error) {
	return with(s, func(i *instance) ([]string, error) {
		handle, err := i.compile(s)
		if err != nil {
			return nil, err
		}
		list, err := i.references(references, Limits{})
		if err != nil {
			return nil, err
		}
		defer i.call("cpx_references_free", list)
		text, length := pass(i, lang)
		names, err := i.make("cpx_style_modules", handle, text, length, list)
		if err != nil {
			return nil, err
		}
		return i.take(names), nil
	})
}

// WithModules is for CSL-M. It returns a style that also has these modules.
func (s *Style) WithModules(modules map[string][]byte) (*Style, error) {
	style := &Style{xml: s.xml, limits: s.limits, modules: slices.Clone(s.modules)}
	for _, name := range slices.Sorted(maps.Keys(modules)) {
		style.modules = append(style.modules, styleModule{name, bytes.Clone(modules[name])})
	}
	return style.check()
}

// A locale stays in an instance for the next document.
type locale struct {
	xml    []byte
	limits Limits
	handle uint32
}

const largestIdleLocales = 8

// loadLocales returns the handles of the locales that a document needs.
func (i *instance) loadLocales(style uint32, settings *settings) ([]uint32, error) {
	wanted, err := i.localesOf(style, settings.lang)
	if err != nil {
		return nil, err
	}
	if len(i.locales) > largestIdleLocales {
		for _, l := range i.locales {
			i.call("cpx_locale_free", l.handle)
		}
		i.locales = nil
	}
	var handles []uint32
	for _, lang := range wanted {
		if settings.locales == nil {
			break
		}
		xml, err := fs.ReadFile(settings.locales, "locales-"+lang+".xml")
		if errors.Is(err, fs.ErrNotExist) {
			continue
		}
		if err != nil {
			return nil, err
		}
		handle, err := i.locale(xml, settings.limits)
		if err != nil {
			return nil, err
		}
		handles = append(handles, handle)
	}
	if handles == nil {
		return nil, newError(ErrInvalid, "there is no file locales-*.xml for %s; get them from "+
			"https://github.com/citation-style-language/locales and use WithLocales",
			strings.Join(wanted, ", "))
	}
	return handles, nil
}

func (i *instance) locale(xml []byte, limits Limits) (uint32, error) {
	for _, known := range i.locales {
		if known.limits == limits && bytes.Equal(known.xml, xml) {
			return known.handle, nil
		}
	}
	defer i.release()
	raw, err := i.limits(limits)
	if err != nil {
		return 0, err
	}
	defer i.call("cpx_limits_free", raw)
	text, length := pass(i, xml)
	handle, err := i.make("cpx_locale_parse", text, length, raw)
	if err != nil {
		return 0, err
	}
	i.locales = append(i.locales, locale{xml, limits, handle})
	return handle, nil
}

// references parses CSL-JSON.
func (i *instance) references(json []byte, limits Limits) (uint32, error) {
	defer i.release()
	raw, err := i.limits(limits)
	if err != nil {
		return 0, err
	}
	defer i.call("cpx_limits_free", raw)
	text, length := pass(i, json)
	return i.make("cpx_references_parse", text, length, raw)
}

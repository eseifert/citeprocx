package citeprocx

import "io/fs"

// A Format is the form of all texts of a document.
type Format int

const (
	HTML Format = iota
	// Plain is text without markup. It is not escaped, so a template must do it.
	Plain
	LaTeX
	Typst
	RTF
	Markdown
	ReStructuredText
	// Runs is for programs that draw the text themselves. [ParseRuns] takes it
	// apart.
	Runs
)

type settings struct {
	lang    string
	locales fs.FS
	format  Format
	links   bool
	limits  Limits
}

// A StyleOption is an option of [ParseStyle].
type StyleOption interface{ applyToStyle(*Style) }

// A DocumentOption is an option of [NewDocument].
type DocumentOption interface{ applyToDocument(*settings) }

// An Option is an option of both.
type Option interface {
	StyleOption
	DocumentOption
}

type documentOption func(*settings)

func (o documentOption) applyToDocument(s *settings) { o(s) }

// WithLocales sets where the locale files are. Only those that the style needs
// are opened. They are named like locales-en-US.xml, as in
// https://github.com/citation-style-language/locales. The file system can be a
// directory or embedded into the program.
func WithLocales(files fs.FS) DocumentOption {
	return documentOption(func(s *settings) { s.locales = files })
}

// WithLang sets the language of the document, such as "de-AT". By default it is
// that of the style.
func WithLang(lang string) DocumentOption {
	return documentOption(func(s *settings) { s.lang = lang })
}

// WithFormat sets the form of all texts, by default [HTML].
func WithFormat(format Format) DocumentOption {
	return documentOption(func(s *settings) { s.format = format })
}

// WithLinks makes links of the variables URL, DOI, PMID and PMCID.
func WithLinks() DocumentOption {
	return documentOption(func(s *settings) { s.links = true })
}

type limitsOption Limits

func (o limitsOption) applyToStyle(s *Style)       { s.limits = Limits(o) }
func (o limitsOption) applyToDocument(s *settings) { s.limits = Limits(o) }

// WithLimits changes the upper bounds for untrusted input.
func WithLimits(limits Limits) Option { return limitsOption(limits) }

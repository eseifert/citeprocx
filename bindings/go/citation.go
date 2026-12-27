package citeprocx

// Authors tells what a cite shows of the authors, or of what the style puts in
// their place.
type Authors string

const (
	AuthorsShown Authors = ""
	// AuthorsHidden leaves them out, as in "(1999)", because they stand in the
	// text.
	AuthorsHidden Authors = "hidden"
	// AuthorsOnly shows nothing else. For "Doe (1999)", cite the reference with
	// AuthorsOnly and then with AuthorsHidden.
	AuthorsOnly Authors = "only"
)

// A Cite is a reference within a citation.
type Cite struct {
	// ID is the id of the reference.
	ID string `json:"id"`
	// Locator is the place in the source, for example a page.
	Locator string `json:"locator,omitempty"`
	// Label is the kind of locator, for example "chapter". Empty means pages.
	Label string `json:"label,omitempty"`
	// Prefix is the text in front of it. It may contain the same markup as a
	// title.
	Prefix string `json:"prefix,omitempty"`
	Suffix string `json:"suffix,omitempty"`
	// Authors are shown by default.
	Authors Authors `json:"authors,omitempty"`
}

// A Citation is one or more references that are cited at the same place.
type Citation struct {
	Cites []Cite `json:"cites"`
	// Note is the number of its footnote or endnote, or zero in the text.
	Note uint32 `json:"note,omitempty"`
}

// Cited returns a citation of references without locators.
func Cited(ids ...string) Citation {
	cites := make([]Cite, len(ids))
	for n, id := range ids {
		cites[n].ID = id
	}
	return Citation{Cites: cites}
}

// citation makes a handle.
func (i *instance) citation(c Citation) (uint32, error) {
	defer i.release()
	handle := i.call("cpx_citation_new", c.Note)
	add := func(cite Cite) error {
		id, length := pass(i, cite.ID)
		if err := i.run("cpx_citation_add", handle, id, length); err != nil {
			return err
		}
		for part, value := range [...]string{cite.Locator, cite.Label, cite.Prefix, cite.Suffix} {
			if value == "" {
				continue
			}
			text, length := pass(i, value)
			if err := i.run("cpx_citation_set", handle, uint32(part), text, length); err != nil {
				return err
			}
		}
		switch cite.Authors {
		case AuthorsShown, "shown":
			return nil
		case AuthorsHidden:
			return i.run("cpx_citation_set_authors", handle, 1)
		case AuthorsOnly:
			return i.run("cpx_citation_set_authors", handle, 2)
		}
		return newError(ErrArgument, "%q says nothing about the authors", cite.Authors)
	}
	for _, cite := range c.Cites {
		if err := add(cite); err != nil {
			i.call("cpx_citation_free", handle)
			return 0, err
		}
		i.release()
	}
	return handle, i.broken
}

// An Entry is an entry of the bibliography.
type Entry struct {
	ID   string
	Text string
	// Label is what stands in the left margin, for example "[1] ", without
	// markup. It is empty if the style has no such part, and it is also in Text.
	Label string
}

// Rendered is a reference as it looks without any others.
type Rendered struct {
	Citation string
	// Text is the entry of the bibliography, or empty if the style has none.
	Text string
	// Label is the label of the entry.
	Label string
	// Err is an [ErrLimit] if the reference exceeds a limit. Then there are no
	// texts.
	Err error
}

// A Change is a new text and the position of its citation or bibliography entry.
type Change struct {
	Index int
	Text  string
}

// Changes are what an update has changed.
type Changes struct {
	Citations []Change
	Entries   []Change
	// Order tells whether entries of the bibliography were added, removed or
	// moved.
	Order bool
}

// A Look is a set of properties of a [Run].
type Look uint32

const (
	Italic Look = 1 << iota
	Oblique
	Bold
	Light
	SmallCaps
	Underline
	Superscript
	Subscript
	// StartsPart means that the run is the first one in one of the parts that
	// the other names stand for, or behind it.
	StartsPart
	Paragraph
	LeftMargin
	RightInline
	Indent
)

// A Run is a piece of text that looks the same everywhere.
type Run struct {
	Text string
	Look Look
	// Link is the target of the link to which the run belongs, or empty.
	Link string
}

// ParseRuns takes a text of a document with the format [Runs] apart.
func ParseRuns(text string) ([]Run, error) {
	return with(nil, func(i *instance) ([]Run, error) {
		address, length := pass(i, text)
		handle, err := i.make("cpx_runs_parse", address, length)
		if err != nil {
			return nil, err
		}
		defer i.call("cpx_runs_free", handle)
		texts := i.texts(i.call("cpx_runs_texts", handle))
		looks := i.numbers(i.call("cpx_runs_looks", handle), uint32(len(texts)))
		links := i.texts(i.call("cpx_runs_links", handle))
		if i.broken != nil {
			return nil, i.broken
		}
		runs := make([]Run, len(texts))
		for n := range runs {
			runs[n] = Run{texts[n], Look(looks[n]), links[n]}
		}
		return runs, nil
	})
}

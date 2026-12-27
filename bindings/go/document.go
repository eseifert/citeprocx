package citeprocx

import (
	"encoding/json"
	"runtime"
	"sync"
)

// A Document has citations and a bibliography.
//
// Edits are cheap and only collected. [Document.Update] renders them and returns
// the new texts. Reading a text before that is an error, because it could be out
// of date.
//
// A document takes about 2 MB of memory or more, so close it when it is no longer
// needed. Several goroutines can use it, but only one at a time makes progress.
type Document struct {
	mutex    sync.Mutex
	instance *instance
	handle   uint32
	// Edits that no update has rendered.
	isPending bool
	closed    error
	cleanup   runtime.Cleanup
}

// NewDocument makes an empty document. The option [WithLocales] is necessary.
func NewDocument(style *Style, options ...DocumentOption) (*Document, error) {
	var s settings
	for _, option := range options {
		option.applyToDocument(&s)
	}
	i, err := acquire(style)
	if err != nil {
		return nil, err
	}
	handle, err := i.document(style, &s)
	if err != nil {
		giveBack(i)
		return nil, err
	}
	i.release()
	d := &Document{instance: i, handle: handle}
	// The runtime knows all instances, so the garbage collector finds none.
	d.cleanup = runtime.AddCleanup(d, func(i *instance) { i.close() }, i)
	return d, nil
}

// document makes a handle.
func (i *instance) document(style *Style, s *settings) (uint32, error) {
	compiled, err := i.compile(style)
	if err != nil {
		return 0, err
	}
	locales, err := i.loadLocales(compiled, s)
	if err != nil {
		return 0, err
	}
	limits, err := i.limits(s.limits)
	if err != nil {
		return 0, err
	}
	defer i.call("cpx_limits_free", limits)
	lang, length := pass(i, s.lang)
	list, count := i.passNumbers(locales)
	document, err := i.make("cpx_document_new", compiled, lang, length, list, count,
		uint32(s.format), limits)
	if err == nil && s.links {
		err = i.run("cpx_document_set_links", document, 1)
	}
	return document, err
}

// Close frees the memory of the document. It is an error to use it afterwards,
// but not to close it again.
func (d *Document) Close() error {
	d.mutex.Lock()
	defer d.mutex.Unlock()
	if d.closed != nil {
		return nil
	}
	d.closed = newError(ErrArgument, "the document is closed")
	d.cleanup.Stop()
	d.instance.call("cpx_document_free", d.handle)
	giveBack(d.instance)
	d.instance = nil
	return nil
}

// use runs something with the instance while no other goroutine can.
func use[T any](d *Document, body func(*instance) (T, error)) (T, error) {
	d.mutex.Lock()
	defer d.mutex.Unlock()
	var none T
	if d.closed != nil {
		return none, d.closed
	}
	i := d.instance
	value, err := body(i)
	i.release()
	if err == nil {
		err = i.broken
	}
	if err != nil {
		return none, err
	}
	return value, nil
}

// read is like use for texts, which must be up to date.
func read[T any](d *Document, body func(*instance) (T, error)) (T, error) {
	return use(d, func(i *instance) (T, error) {
		if d.isPending {
			var none T
			return none, newError(ErrPending, "the document has edits, call Update to render them")
		}
		return body(i)
	})
}

func (d *Document) edit(body func(*instance) error) error {
	_, err := use(d, func(i *instance) (struct{}, error) {
		err := body(i)
		if err == nil {
			d.isPending = true
		}
		return struct{}{}, err
	})
	return err
}

// check compares an index with the number of citations.
func (d *Document) check(index, extra int) (uint32, error) {
	count := int(d.instance.call("cpx_document_citation_count", d.handle))
	if index < 0 || index >= count+extra {
		return 0, newError(ErrArgument, "there is no citation %d, only %d", index, count)
	}
	return uint32(index), nil
}

// SetStyle changes the style, the language and the locales, but keeps everything
// else. The format and the limits stay as they are.
func (d *Document) SetStyle(style *Style, options ...DocumentOption) error {
	var s settings
	for _, option := range options {
		option.applyToDocument(&s)
	}
	return d.edit(func(i *instance) error {
		compiled, err := i.compile(style)
		if err != nil {
			return err
		}
		locales, err := i.loadLocales(compiled, &s)
		if err != nil {
			return err
		}
		lang, length := pass(i, s.lang)
		list, count := i.passNumbers(locales)
		return i.run("cpx_document_set_style", d.handle, compiled, lang, length, list, count)
	})
}

// AddReferences adds references. One with a known ID replaces the old one. They
// only appear in the bibliography if they are cited or listed as uncited.
func (d *Document) AddReferences(references ...Reference) error {
	raw, err := listOf(references)
	if err != nil {
		return err
	}
	return d.AddJSON(raw)
}

// listOf writes references as CSL-JSON, for which an empty slice may be nil.
func listOf(references []Reference) ([]byte, error) {
	if len(references) == 0 {
		return []byte("[]"), nil
	}
	return json.Marshal(references)
}

// AddJSON adds references in CSL-JSON.
func (d *Document) AddJSON(references []byte) error {
	return d.edit(func(i *instance) error {
		text, length := pass(i, references)
		return i.run("cpx_document_add_json", d.handle, text, length)
	})
}

// RemoveReference removes a reference that is no longer cited.
func (d *Document) RemoveReference(id string) error {
	return d.edit(func(i *instance) error {
		text, length := pass(i, id)
		return i.run("cpx_document_remove_reference", d.handle, text, length)
	})
}

// SetUncited sets the references that stand in the bibliography without a
// citation.
func (d *Document) SetUncited(ids ...string) error {
	return d.edit(func(i *instance) error { return i.setUncited(d.handle, ids) })
}

func (i *instance) setUncited(document uint32, ids []string) error {
	var all []byte
	starts := make([]uint32, len(ids))
	lengths := make([]uint32, len(ids))
	for n, id := range ids {
		starts[n], lengths[n] = uint32(len(all)), uint32(len(id))
		all = append(all, id...)
	}
	address, _ := pass(i, all)
	for n := range starts {
		starts[n] += address
	}
	first, _ := i.passNumbers(starts)
	second, count := i.passNumbers(lengths)
	return i.run("cpx_document_set_uncited", document, first, second, count)
}

// Abbreviations are short forms for titles, places, institutions and numbers.
// There is a list for each jurisdiction and one with the name "default" for all
// others. It has a map for each kind of text, such as "container-title".
type Abbreviations map[string]map[string]map[string]string

// SetAbbreviations sets the short forms.
func (d *Document) SetAbbreviations(lists Abbreviations) error {
	raw, err := json.Marshal(lists)
	if err != nil {
		return err
	}
	return d.edit(func(i *instance) error {
		text, length := pass(i, raw)
		return i.run("cpx_document_set_abbreviations", d.handle, text, length)
	})
}

// SetLanguages sets what is shown of fields that the data has in several
// languages.
func (d *Document) SetLanguages(languages Languages) error {
	return d.edit(func(i *instance) error {
		handle, err := i.languages(languages)
		if err != nil {
			return err
		}
		defer i.call("cpx_languages_free", handle)
		return i.run("cpx_document_set_languages", d.handle, handle)
	})
}

// Len returns the number of citations. It is zero if the document is closed.
func (d *Document) Len() int {
	count, _ := use(d, func(i *instance) (int, error) {
		return int(i.call("cpx_document_citation_count", d.handle)), nil
	})
	return count
}

// Append adds a citation at the end.
func (d *Document) Append(citation Citation) error {
	return d.edit(func(i *instance) error {
		handle, err := i.citation(citation)
		if err != nil {
			return err
		}
		defer i.call("cpx_citation_free", handle)
		return i.run("cpx_document_push_citation", d.handle, handle)
	})
}

// Insert adds a citation in front of the one with this index.
func (d *Document) Insert(index int, citation Citation) error {
	return d.place("cpx_document_insert_citation", index, 1, citation)
}

// Replace puts another citation at the place of the one with this index.
func (d *Document) Replace(index int, citation Citation) error {
	return d.place("cpx_document_replace_citation", index, 0, citation)
}

func (d *Document) place(name string, index, extra int, citation Citation) error {
	return d.edit(func(i *instance) error {
		at, err := d.check(index, extra)
		if err != nil {
			return err
		}
		handle, err := i.citation(citation)
		if err != nil {
			return err
		}
		defer i.call("cpx_citation_free", handle)
		return i.run(name, d.handle, at, handle)
	})
}

// Remove removes a citation.
func (d *Document) Remove(index int) error {
	return d.edit(func(i *instance) error {
		at, err := d.check(index, 0)
		if err != nil {
			return err
		}
		return i.run("cpx_document_remove_citation", d.handle, at)
	})
}

// Move moves a citation, so that it has the index to afterwards.
func (d *Document) Move(from, to int) error {
	return d.edit(func(i *instance) error {
		start, err := d.check(from, 0)
		if err != nil {
			return err
		}
		end, err := d.check(to, 0)
		if err != nil {
			return err
		}
		return i.run("cpx_document_move_citation", d.handle, start, end)
	})
}

// SetNote changes the number of the note in which a citation stands.
func (d *Document) SetNote(index int, note uint32) error {
	return d.edit(func(i *instance) error {
		at, err := d.check(index, 0)
		if err != nil {
			return err
		}
		return i.run("cpx_document_set_note", d.handle, at, note)
	})
}

// Update renders everything that has changed since the last update. If one
// citation or entry exceeds a limit, the error names it. The document can be used
// again after the cause is corrected.
func (d *Document) Update() (*Changes, error) {
	return use(d, func(i *instance) (*Changes, error) {
		handle, err := i.make("cpx_document_update", d.handle)
		if err != nil {
			return nil, err
		}
		d.isPending = false
		defer i.call("cpx_changes_free", handle)
		return &Changes{
			Citations: i.changes(handle, "cpx_changes_citations", "cpx_changes_citation_texts"),
			Entries:   i.changes(handle, "cpx_changes_entries", "cpx_changes_entry_texts"),
			Order:     i.call("cpx_changes_order", handle) != 0,
		}, nil
	})
}

func (i *instance) changes(handle uint32, positions, texts string) []Change {
	address := i.call(positions, handle, i.scratch+resultLength)
	indices := i.numbers(address, i.read(resultLength))
	all := i.texts(i.call(texts, handle))
	if i.broken != nil {
		return nil
	}
	changes := make([]Change, len(all))
	for n := range changes {
		changes[n] = Change{int(indices[n]), all[n]}
	}
	return changes
}

// Citation returns the text of a citation.
func (d *Document) Citation(index int) (string, error) {
	return read(d, func(i *instance) (string, error) {
		at, err := d.check(index, 0)
		if err != nil {
			return "", err
		}
		return i.text("cpx_document_citation", d.handle, at), nil
	})
}

// Citations returns the texts of all citations.
func (d *Document) Citations() ([]string, error) {
	return read(d, func(i *instance) ([]string, error) {
		list, err := i.make("cpx_document_citations", d.handle)
		if err != nil {
			return nil, err
		}
		return i.take(list), nil
	})
}

// Bibliography returns the entries, or none if the style has no bibliography.
func (d *Document) Bibliography() ([]Entry, error) {
	return read(d, func(i *instance) ([]Entry, error) {
		lists, err := i.lists(2, "cpx_document_bibliography", d.handle)
		if err != nil {
			return nil, err
		}
		labels, err := i.lists(1, "cpx_document_labels", d.handle)
		if err != nil {
			return nil, err
		}
		entries := make([]Entry, len(lists[0]))
		for n := range entries {
			entries[n] = Entry{ID: lists[0][n], Text: lists[1][n], Label: labels[0][n]}
		}
		return entries, nil
	})
}

// Render renders a citation without adding it, for example for a preview. The
// references must belong to the bibliography since the last update.
func (d *Document) Render(citation Citation) (string, error) {
	return read(d, func(i *instance) (string, error) {
		handle, err := i.citation(citation)
		if err != nil {
			return "", err
		}
		defer i.call("cpx_citation_free", handle)
		list, err := i.make("cpx_document_render_citation", d.handle, handle)
		if err != nil {
			return "", err
		}
		texts := i.take(list)
		if len(texts) == 0 {
			return "", i.broken
		}
		return texts[0], nil
	})
}

// RenderEach renders each reference as if it were the only one in a document. This
// is for lists whose items stand on their own, such as the results of a search. The
// document does not get the references, and those that it has make no difference.
//
// One that exceeds a limit has an error in [Rendered.Err].
func (d *Document) RenderEach(references ...Reference) ([]Rendered, error) {
	raw, err := listOf(references)
	if err != nil {
		return nil, err
	}
	return d.RenderEachJSON(raw)
}

// RenderEachJSON is like [Document.RenderEach] for references in CSL-JSON.
func (d *Document) RenderEachJSON(references []byte) ([]Rendered, error) {
	return use(d, func(i *instance) ([]Rendered, error) {
		text, length := pass(i, references)
		lists, err := i.lists(4, "cpx_document_render_each_json", d.handle, text, length)
		if err != nil {
			return nil, err
		}
		all := make([]Rendered, len(lists[0]))
		for n := range all {
			all[n] = Rendered{Citation: lists[0][n], Text: lists[1][n], Label: lists[2][n]}
			if message := lists[3][n]; message != "" {
				all[n].Err = newError(ErrLimit, "%s", message)
			}
		}
		return all, nil
	})
}

// RenderBibliography renders a bibliography with all of these references.
func RenderBibliography(
	style *Style, references []Reference, options ...DocumentOption,
) ([]Entry, error) {
	raw, err := listOf(references)
	if err != nil {
		return nil, err
	}
	return RenderBibliographyJSON(style, raw, options...)
}

// RenderBibliographyJSON is like [RenderBibliography] for references in CSL-JSON.
func RenderBibliographyJSON(
	style *Style, references []byte, options ...DocumentOption,
) ([]Entry, error) {
	var s settings
	for _, option := range options {
		option.applyToDocument(&s)
	}
	document, err := NewDocument(style, options...)
	if err != nil {
		return nil, err
	}
	defer document.Close()
	err = document.edit(func(i *instance) error {
		list, err := i.references(references, s.limits)
		if err != nil {
			return err
		}
		defer i.call("cpx_references_free", list)
		if err := i.run("cpx_document_add_references", document.handle, list); err != nil {
			return err
		}
		ids, err := i.make("cpx_references_ids", list)
		if err != nil {
			return err
		}
		return i.setUncited(document.handle, i.take(ids))
	})
	if err != nil {
		return nil, err
	}
	if _, err := document.Update(); err != nil {
		return nil, err
	}
	return document.Bibliography()
}

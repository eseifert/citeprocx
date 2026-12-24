package citeprocx

// Limits are upper bounds for untrusted input. Those that are zero keep their
// defaults, which leave ample room above all published styles. They are counted
// in bytes and items, not in time, so that the same input always gives the same
// result.
type Limits struct {
	// XMLBytes is the size of a style or locale file.
	XMLBytes uint32
	// XMLElements is the number of elements in a style or locale file.
	XMLElements uint32
	// XMLDepth is the nesting of elements in a style or locale file.
	XMLDepth uint32
	// MacroDepth is the nesting of macro calls in a style.
	MacroDepth uint32
	// JSONBytes is the size of the references in JSON.
	JSONBytes uint32
	// JSONDepth is the nesting of arrays and objects in the references.
	JSONDepth uint32
	// References is the number of references that are added at once.
	References uint32
	// RenderSteps is the work for one cite or bibliography entry.
	RenderSteps uint32
	// AverageRenderSteps is the work for all cites and entries of one update, on
	// average.
	AverageRenderSteps uint32
	// DisambiguationSteps is the work to tell the ambiguous cites of a document
	// apart.
	DisambiguationSteps uint32
	// AverageDisambiguationSteps is what each reference adds to
	// DisambiguationSteps.
	AverageDisambiguationSteps uint32
	// OutputBytes is the size of one citation or bibliography entry, without
	// markup.
	OutputBytes uint32
	// DocumentBytes is the size of all texts that a document keeps.
	DocumentBytes uint32
}

// limits makes a handle, which is null for the defaults.
func (i *instance) limits(l Limits) (uint32, error) {
	if l == (Limits{}) {
		return 0, nil
	}
	handle := i.call("cpx_limits_new")
	// In the order of the constants in the C interface.
	for which, value := range [...]uint32{
		l.XMLBytes, l.XMLElements, l.XMLDepth, l.MacroDepth, l.JSONBytes, l.JSONDepth,
		l.References, l.RenderSteps, l.AverageRenderSteps, l.DisambiguationSteps,
		l.AverageDisambiguationSteps, l.OutputBytes, l.DocumentBytes,
	} {
		if value == 0 {
			continue
		}
		if err := i.run("cpx_limits_set", handle, uint32(which), value); err != nil {
			i.call("cpx_limits_free", handle)
			return 0, err
		}
	}
	return handle, nil
}

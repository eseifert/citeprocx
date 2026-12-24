package citeprocx

// A Version is one of the languages in which the data has a field.
type Version int

const (
	Original Version = iota
	Transliteration
	Translation
)

// Around are the texts before and behind a further version, such as " [" and "]".
type Around struct{ Prefix, Suffix string }

// Versions are what is shown of a field that the data has in several languages.
type Versions struct {
	// Main takes the first place. The original also stands in for a version that
	// the data does not have.
	Main Version
	// Further versions behind the main one, or nil.
	Original, Transliteration, Translation *Around
}

// Languages are what a document shows of fields that the data has in several
// languages, as in the multi objects of Jurism. The lists contain tags such as
// "ja-alalc97" or "en", the preferred one first.
type Languages struct {
	Transliterations []string
	Translations     []string
	// Sorting are the versions by which references are sorted instead of the
	// original.
	Sorting []string

	Persons      Versions
	Institutions Versions
	// Titles of works, series and events, and genres and media.
	Titles Versions
	// Journals are titles of journals and other containers, and archives.
	Journals   Versions
	Publishers Versions
	// Places of publishers, events and archives, and jurisdictions.
	Places Versions
}

// languages makes a handle.
func (i *instance) languages(l Languages) (uint32, error) {
	defer i.release()
	handle := i.call("cpx_languages_new")
	fill := func() error {
		for n, tags := range [...][]string{l.Transliterations, l.Translations, l.Sorting} {
			for _, tag := range tags {
				text, length := pass(i, tag)
				err := i.run("cpx_languages_add", handle, uint32(n+1), text, length)
				if err != nil {
					return err
				}
			}
		}
		groups := [...]Versions{
			l.Persons, l.Institutions, l.Titles, l.Journals, l.Publishers, l.Places,
		}
		for fields, group := range groups {
			err := i.run("cpx_languages_set_main", handle, uint32(fields), uint32(group.Main))
			if err != nil {
				return err
			}
			further := [...]*Around{group.Original, group.Transliteration, group.Translation}
			for version, around := range further {
				if around == nil {
					continue
				}
				prefix, prefixLength := pass(i, around.Prefix)
				suffix, suffixLength := pass(i, around.Suffix)
				err := i.run("cpx_languages_show", handle, uint32(fields), uint32(version),
					prefix, prefixLength, suffix, suffixLength)
				if err != nil {
					return err
				}
			}
		}
		return nil
	}
	if err := fill(); err != nil {
		i.call("cpx_languages_free", handle)
		return 0, err
	}
	return handle, nil
}

package citeprocx

// A Reference is a source with the fields of CSL-JSON. Empty ones are left out.
// Use [Document.AddJSON] for data that has further fields.
type Reference struct {
	ID string `json:"id"`
	// Type is the type of CSL, such as "book" or "article-journal".
	Type string `json:"type"`

	Abstract               string `json:"abstract,omitempty"`
	Annote                 string `json:"annote,omitempty"`
	Archive                string `json:"archive,omitempty"`
	ArchiveCollection      string `json:"archive_collection,omitempty"`
	ArchiveLocation        string `json:"archive_location,omitempty"`
	ArchivePlace           string `json:"archive-place,omitempty"`
	Authority              string `json:"authority,omitempty"`
	CallNumber             string `json:"call-number,omitempty"`
	CitationKey            string `json:"citation-key,omitempty"`
	CitationLabel          string `json:"citation-label,omitempty"`
	CollectionTitle        string `json:"collection-title,omitempty"`
	ContainerTitle         string `json:"container-title,omitempty"`
	ContainerTitleShort    string `json:"container-title-short,omitempty"`
	Dimensions             string `json:"dimensions,omitempty"`
	Division               string `json:"division,omitempty"`
	DOI                    string `json:"DOI,omitempty"`
	EventTitle             string `json:"event-title,omitempty"`
	EventPlace             string `json:"event-place,omitempty"`
	Genre                  string `json:"genre,omitempty"`
	ISBN                   string `json:"ISBN,omitempty"`
	ISSN                   string `json:"ISSN,omitempty"`
	Jurisdiction           string `json:"jurisdiction,omitempty"`
	Keyword                string `json:"keyword,omitempty"`
	Language               string `json:"language,omitempty"`
	License                string `json:"license,omitempty"`
	Medium                 string `json:"medium,omitempty"`
	Note                   string `json:"note,omitempty"`
	OriginalPublisher      string `json:"original-publisher,omitempty"`
	OriginalPublisherPlace string `json:"original-publisher-place,omitempty"`
	OriginalTitle          string `json:"original-title,omitempty"`
	PartTitle              string `json:"part-title,omitempty"`
	PMCID                  string `json:"PMCID,omitempty"`
	PMID                   string `json:"PMID,omitempty"`
	Publisher              string `json:"publisher,omitempty"`
	PublisherPlace         string `json:"publisher-place,omitempty"`
	References             string `json:"references,omitempty"`
	ReviewedGenre          string `json:"reviewed-genre,omitempty"`
	ReviewedTitle          string `json:"reviewed-title,omitempty"`
	Scale                  string `json:"scale,omitempty"`
	Source                 string `json:"source,omitempty"`
	Status                 string `json:"status,omitempty"`
	Title                  string `json:"title,omitempty"`
	TitleShort             string `json:"title-short,omitempty"`
	URL                    string `json:"URL,omitempty"`
	Version                string `json:"version,omitempty"`
	VolumeTitle            string `json:"volume-title,omitempty"`
	YearSuffix             string `json:"year-suffix,omitempty"`
	ChapterNumber          string `json:"chapter-number,omitempty"`
	CollectionNumber       string `json:"collection-number,omitempty"`
	Edition                string `json:"edition,omitempty"`
	Issue                  string `json:"issue,omitempty"`
	Number                 string `json:"number,omitempty"`
	NumberOfPages          string `json:"number-of-pages,omitempty"`
	NumberOfVolumes        string `json:"number-of-volumes,omitempty"`
	Page                   string `json:"page,omitempty"`
	PageFirst              string `json:"page-first,omitempty"`
	PartNumber             string `json:"part-number,omitempty"`
	PrintingNumber         string `json:"printing-number,omitempty"`
	Section                string `json:"section,omitempty"`
	SupplementNumber       string `json:"supplement-number,omitempty"`
	Volume                 string `json:"volume,omitempty"`

	Author            []Name `json:"author,omitempty"`
	Chair             []Name `json:"chair,omitempty"`
	CollectionEditor  []Name `json:"collection-editor,omitempty"`
	Compiler          []Name `json:"compiler,omitempty"`
	Composer          []Name `json:"composer,omitempty"`
	ContainerAuthor   []Name `json:"container-author,omitempty"`
	Contributor       []Name `json:"contributor,omitempty"`
	Curator           []Name `json:"curator,omitempty"`
	Director          []Name `json:"director,omitempty"`
	Editor            []Name `json:"editor,omitempty"`
	EditorialDirector []Name `json:"editorial-director,omitempty"`
	ExecutiveProducer []Name `json:"executive-producer,omitempty"`
	Guest             []Name `json:"guest,omitempty"`
	Host              []Name `json:"host,omitempty"`
	Illustrator       []Name `json:"illustrator,omitempty"`
	Interviewer       []Name `json:"interviewer,omitempty"`
	Narrator          []Name `json:"narrator,omitempty"`
	Organizer         []Name `json:"organizer,omitempty"`
	OriginalAuthor    []Name `json:"original-author,omitempty"`
	Performer         []Name `json:"performer,omitempty"`
	Producer          []Name `json:"producer,omitempty"`
	Recipient         []Name `json:"recipient,omitempty"`
	ReviewedAuthor    []Name `json:"reviewed-author,omitempty"`
	ScriptWriter      []Name `json:"script-writer,omitempty"`
	SeriesCreator     []Name `json:"series-creator,omitempty"`
	Translator        []Name `json:"translator,omitempty"`

	Accessed      *Date `json:"accessed,omitempty"`
	AvailableDate *Date `json:"available-date,omitempty"`
	EventDate     *Date `json:"event-date,omitempty"`
	Issued        *Date `json:"issued,omitempty"`
	OriginalDate  *Date `json:"original-date,omitempty"`
	Submitted     *Date `json:"submitted,omitempty"`
}

// A Name is a person or an institution. Institutions only have a Literal.
type Name struct {
	Family string `json:"family,omitempty"`
	Given  string `json:"given,omitempty"`
	// DroppingParticle is left out if only the family name is shown, as in
	// "Ludwig van Beethoven".
	DroppingParticle string `json:"dropping-particle,omitempty"`
	// NonDroppingParticle always stands with the family name, as in "Willem de
	// Kooning".
	NonDroppingParticle string `json:"non-dropping-particle,omitempty"`
	Suffix              string `json:"suffix,omitempty"`
	Literal             string `json:"literal,omitempty"`
}

// A Date is a date or a range of dates.
type Date struct {
	// Parts are one or two lists with the year, the month and the day. The last
	// ones may be missing.
	Parts [][]int `json:"date-parts,omitempty"`
	// Season is a number from 1 for spring to 4 for winter.
	Season int `json:"season,omitempty"`
	// Circa means that the date is not certain.
	Circa bool `json:"circa,omitempty"`
	// Literal is a date in words.
	Literal string `json:"literal,omitempty"`
	// Raw is a date in one of the forms of EDTF, such as "2020-05-17".
	Raw string `json:"raw,omitempty"`
}

// On returns a date. The month and the day may be missing.
func On(year int, monthAndDay ...int) *Date {
	return &Date{Parts: [][]int{append([]int{year}, monthAndDay...)}}
}

//! The words of CSL: variables, item types, terms and attribute values.
//!
//! The lists follow the CSL 1.0.2 schema and the CSL-M schema (both MIT
//! licensed). Names that only CSL-M knows are marked, but accepted everywhere,
//! because a plain style that uses one gets an empty value either way.

/// Declares an enum whose variants stand for fixed words in the input.
macro_rules! words {
    ($(#[$meta:meta])* $name:ident { $($(#[$inner:meta])* $variant:ident = $text:literal,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum $name { $($(#[$inner])* $variant,)* }

        #[allow(dead_code)]
        impl $name {
            /// All words with their text, in the order of declaration.
            pub const ALL: &'static [(&'static str, Self)] = &[$(($text, Self::$variant),)*];
            const SORTED: [(&'static str, Self); Self::ALL.len()] =
                crate::vocab::sorted([$(($text, Self::$variant),)*]);

            pub fn parse(text: &str) -> Option<Self> {
                let i = Self::SORTED.binary_search_by(|(word, _)| (*word).cmp(text)).ok()?;
                Self::SORTED.get(i).map(|(_, value)| *value)
            }

            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text,)* }
            }
        }
    };
}

pub(crate) use words;

/// Sorts a word list at compile time, so that lookup is a binary search
/// whatever order the declaration has.
pub(crate) const fn sorted<T: Copy, const N: usize>(
    mut words: [(&'static str, T); N],
) -> [(&'static str, T); N] {
    let mut i = 1;
    while i < N {
        let mut j = i;
        while j > 0 && less(words[j].0.as_bytes(), words[j - 1].0.as_bytes()) {
            words.swap(j, j - 1);
            j -= 1;
        }
        i += 1;
    }
    words
}

const fn less(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    while i < a.len() && i < b.len() {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
        i += 1;
    }
    a.len() < b.len()
}

words! {
/// The variables of a reference, grouped by kind: dates, names, numbers, text.
Variable {
    Accessed = "accessed",
    AvailableDate = "available-date",
    EventDate = "event-date",
    Issued = "issued",
    OriginalDate = "original-date",
    Submitted = "submitted",
    // CSL-M
    AltIssued = "alt-issued",
    LocatorDate = "locator-date",
    PublicationDate = "publication-date",

    // Names
    Author = "author",
    Chair = "chair",
    CollectionEditor = "collection-editor",
    Compiler = "compiler",
    Composer = "composer",
    ContainerAuthor = "container-author",
    Contributor = "contributor",
    Curator = "curator",
    Director = "director",
    Editor = "editor",
    EditorTranslator = "editor-translator",
    EditorialDirector = "editorial-director",
    ExecutiveProducer = "executive-producer",
    Guest = "guest",
    Host = "host",
    Illustrator = "illustrator",
    Interviewer = "interviewer",
    Narrator = "narrator",
    Organizer = "organizer",
    OriginalAuthor = "original-author",
    Performer = "performer",
    Producer = "producer",
    Recipient = "recipient",
    ReviewedAuthor = "reviewed-author",
    ScriptWriter = "script-writer",
    SeriesCreator = "series-creator",
    Translator = "translator",
    // CSL-M
    AltTranslator = "alt-translator",
    Commenter = "commenter",
    Committee = "committee",
    Dummy = "dummy",

    // Numbers
    ChapterNumber = "chapter-number",
    CitationNumber = "citation-number",
    CollectionNumber = "collection-number",
    Edition = "edition",
    FirstReferenceNoteNumber = "first-reference-note-number",
    Issue = "issue",
    Locator = "locator",
    Number = "number",
    NumberOfPages = "number-of-pages",
    NumberOfVolumes = "number-of-volumes",
    Page = "page",
    PageFirst = "page-first",
    PartNumber = "part-number",
    PrintingNumber = "printing-number",
    Section = "section",
    SupplementNumber = "supplement-number",
    Version = "version",
    Volume = "volume",
    // CSL-M
    DocumentNumber = "document-number",
    LocatorExtra = "locator-extra",
    Supplement = "supplement",

    // Text
    Abstract = "abstract",
    Annote = "annote",
    Archive = "archive",
    ArchivePlace = "archive-place",
    ArchiveCollection = "archive_collection",
    ArchiveLocation = "archive_location",
    Authority = "authority",
    CallNumber = "call-number",
    CitationKey = "citation-key",
    CitationLabel = "citation-label",
    CollectionTitle = "collection-title",
    ContainerTitle = "container-title",
    ContainerTitleShort = "container-title-short",
    Dimensions = "dimensions",
    Division = "division",
    Doi = "DOI",
    Event = "event",
    EventPlace = "event-place",
    EventTitle = "event-title",
    Genre = "genre",
    Isbn = "ISBN",
    Issn = "ISSN",
    Jurisdiction = "jurisdiction",
    Keyword = "keyword",
    Language = "language",
    License = "license",
    Medium = "medium",
    Note = "note",
    OriginalPublisher = "original-publisher",
    OriginalPublisherPlace = "original-publisher-place",
    OriginalTitle = "original-title",
    PartTitle = "part-title",
    Pmcid = "PMCID",
    Pmid = "PMID",
    Publisher = "publisher",
    PublisherPlace = "publisher-place",
    References = "references",
    ReviewedGenre = "reviewed-genre",
    ReviewedTitle = "reviewed-title",
    Scale = "scale",
    Source = "source",
    Status = "status",
    Title = "title",
    TitleShort = "title-short",
    Url = "URL",
    VolumeTitle = "volume-title",
    YearSuffix = "year-suffix",
    // CSL-M
    AdminFlag = "admin-flag",
    AltContainerTitle = "alt-container-title",
    AltTitle = "alt-title",
    Country = "country",
    CourtClass = "court-class",
    DocumentName = "document-name",
    FirstContainerReferenceNoteNumber = "first-container-reference-note-number",
    GazetteFlag = "gazette-flag",
    Hereinafter = "hereinafter",
    LanguageName = "language-name",
    LanguageNameOriginal = "language-name-original",
    TitleMain = "title-main",
    TitleSub = "title-sub",
}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariableKind {
    Date,
    Names,
    Number,
    Text,
}

impl Variable {
    /// The kind of value a variable has in plain CSL. In CSL-M, `authority`
    /// holds names as well.
    pub fn kind(self) -> VariableKind {
        if self <= Self::PublicationDate {
            VariableKind::Date
        } else if self <= Self::Dummy {
            VariableKind::Names
        } else if self <= Self::Supplement {
            VariableKind::Number
        } else {
            VariableKind::Text
        }
    }
}

words! {
/// The type of a reference.
ItemType {
    Article = "article",
    ArticleJournal = "article-journal",
    ArticleMagazine = "article-magazine",
    ArticleNewspaper = "article-newspaper",
    Bill = "bill",
    Book = "book",
    Broadcast = "broadcast",
    Chapter = "chapter",
    Classic = "classic",
    Collection = "collection",
    Dataset = "dataset",
    Document = "document",
    Entry = "entry",
    EntryDictionary = "entry-dictionary",
    EntryEncyclopedia = "entry-encyclopedia",
    Event = "event",
    Figure = "figure",
    Graphic = "graphic",
    Hearing = "hearing",
    Interview = "interview",
    LegalCase = "legal_case",
    Legislation = "legislation",
    Manuscript = "manuscript",
    Map = "map",
    MotionPicture = "motion_picture",
    MusicalScore = "musical_score",
    Pamphlet = "pamphlet",
    PaperConference = "paper-conference",
    Patent = "patent",
    Performance = "performance",
    Periodical = "periodical",
    PersonalCommunication = "personal_communication",
    Post = "post",
    PostWeblog = "post-weblog",
    Regulation = "regulation",
    Report = "report",
    Review = "review",
    ReviewBook = "review-book",
    Software = "software",
    Song = "song",
    Speech = "speech",
    Standard = "standard",
    Thesis = "thesis",
    Treaty = "treaty",
    Webpage = "webpage",
    // CSL-M
    Gazette = "gazette",
    LegalCommentary = "legal_commentary",
    Video = "video",
}
}

/// A set of item types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemTypes(u64);

const _: () = assert!(ItemType::ALL.len() <= 64);

impl ItemTypes {
    pub fn insert(&mut self, item_type: ItemType) {
        self.0 |= 1 << item_type as u8;
    }

    pub fn contains(self, item_type: ItemType) -> bool {
        self.0 & (1 << item_type as u8) != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn with(self, others: Self) -> Self {
        ItemTypes(self.0 | others.0)
    }

    /// Reads a list whose items are separated by spaces. Types that this
    /// version does not know have no references.
    pub fn parse(list: &str) -> Self {
        let mut types = Self::default();
        let known = list.split_ascii_whitespace().filter_map(ItemType::parse);
        known.for_each(|item_type| types.insert(item_type));
        types
    }
}

words! {
/// The localized terms except ordinals, which have rules of their own. The
/// labels of locators are terms as well.
Term {
    Accessed = "accessed",
    Act = "act",
    Ad = "ad",
    AdvanceOnlinePublication = "advance-online-publication",
    Album = "album",
    Amendment = "amendment",
    And = "and",
    AndOthers = "and others",
    Annotation = "annotation",
    Anonymous = "anonymous",
    Appendix = "appendix",
    Article = "article",
    ArticleJournal = "article-journal",
    ArticleLocator = "article-locator",
    ArticleMagazine = "article-magazine",
    ArticleNewspaper = "article-newspaper",
    At = "at",
    AudioRecording = "audio-recording",
    Author = "author",
    Authority = "authority",
    AvailableAt = "available at",
    Bc = "bc",
    Bce = "bce",
    Bibliography = "bibliography",
    Bill = "bill",
    Book = "book",
    Broadcast = "broadcast",
    By = "by",
    Canon = "canon",
    Ce = "ce",
    Chair = "chair",
    CapitalChapter = "Chapter",
    Chapter = "chapter",
    ChapterNumber = "chapter-number",
    Circa = "circa",
    CitationNumber = "citation-number",
    Cited = "cited",
    Classic = "classic",
    Clause = "clause",
    CloseInnerQuote = "close-inner-quote",
    CloseQuote = "close-quote",
    Collection = "collection",
    CollectionEditor = "collection-editor",
    CollectionNumber = "collection-number",
    Colon = "colon",
    Column = "column",
    Comma = "comma",
    Comment = "comment",
    Commenter = "commenter",
    Committee = "committee",
    Compiler = "compiler",
    Composer = "composer",
    ContainerAuthor = "container-author",
    Contributor = "contributor",
    Curator = "curator",
    Dataset = "dataset",
    Decision = "decision",
    Department = "department",
    Director = "director",
    Division = "division",
    Document = "document",
    Edition = "edition",
    Editor = "editor",
    EditorTranslator = "editor-translator",
    EditorialDirector = "editorial-director",
    Editortranslator = "editortranslator",
    Elocation = "elocation",
    Email = "email",
    Entry = "entry",
    EntryDictionary = "entry-dictionary",
    EntryEncyclopedia = "entry-encyclopedia",
    Equation = "equation",
    EtAl = "et-al",
    Event = "event",
    Example = "example",
    ExecutiveProducer = "executive-producer",
    Field = "field",
    Figure = "figure",
    Film = "film",
    FirstReferenceNoteNumber = "first-reference-note-number",
    Folio = "folio",
    Forthcoming = "forthcoming",
    From = "from",
    Gazette = "gazette",
    Graphic = "graphic",
    Guest = "guest",
    Hearing = "hearing",
    Henceforth = "henceforth",
    Host = "host",
    Hypothetical = "hypothetical",
    Ibid = "ibid",
    Illustration = "illustration",
    Illustrator = "illustrator",
    In = "in",
    InPress = "in press",
    InstantMessage = "instant-message",
    Internet = "internet",
    Interview = "interview",
    Interviewer = "interviewer",
    Introduction = "introduction",
    Issue = "issue",
    LegalCase = "legal_case",
    LegalCommentary = "legal_commentary",
    Legislation = "legislation",
    Letter = "letter",
    Line = "line",
    LocCit = "loc-cit",
    Manuscript = "manuscript",
    Map = "map",
    Month01 = "month-01",
    Month02 = "month-02",
    Month03 = "month-03",
    Month04 = "month-04",
    Month05 = "month-05",
    Month06 = "month-06",
    Month07 = "month-07",
    Month08 = "month-08",
    Month09 = "month-09",
    Month10 = "month-10",
    Month11 = "month-11",
    Month12 = "month-12",
    MotionPicture = "motion_picture",
    MusicalScore = "musical_score",
    Narrator = "narrator",
    NoDate = "no date",
    NoPlace = "no-place",
    NoPublisher = "no-publisher",
    Note = "note",
    Number = "number",
    NumberOfPages = "number-of-pages",
    NumberOfVolumes = "number-of-volumes",
    On = "on",
    Online = "online",
    OpCit = "op-cit",
    OpenInnerQuote = "open-inner-quote",
    OpenQuote = "open-quote",
    Opus = "opus",
    Organizer = "organizer",
    OriginalAuthor = "original-author",
    OriginalWorkPublished = "original-work-published",
    Page = "page",
    PageFirst = "page-first",
    PageRangeDelimiter = "page-range-delimiter",
    Pamphlet = "pamphlet",
    PaperConference = "paper-conference",
    Paragraph = "paragraph",
    Part = "part",
    Patent = "patent",
    Performance = "performance",
    Performer = "performer",
    Periodical = "periodical",
    PersonalMessage = "personal-communication",
    PersonalCommunication = "personal_communication",
    Podcast = "podcast",
    PodcastEpisode = "podcast-episode",
    Post = "post",
    PostWeblog = "post-weblog",
    Preamble = "preamble",
    Preprint = "preprint",
    PresentedAt = "presented at",
    Principle = "principle",
    Printing = "printing",
    Producer = "producer",
    Publication = "publication",
    RadioBroadcast = "radio-broadcast",
    RadioSeries = "radio-series",
    RadioSeriesEpisode = "radio-series-episode",
    Randnummer = "randnummer",
    Recipient = "recipient",
    Reference = "reference",
    Regulation = "regulation",
    Report = "report",
    Retrieved = "retrieved",
    Review = "review",
    ReviewBook = "review-book",
    ReviewOf = "review-of",
    ReviewedAuthor = "reviewed-author",
    Rule = "rule",
    Scale = "scale",
    Scene = "scene",
    Schedule = "schedule",
    ScriptWriter = "script-writer",
    Season01 = "season-01",
    Season02 = "season-02",
    Season03 = "season-03",
    Season04 = "season-04",
    CapitalSection = "Section",
    Section = "section",
    Semicolon = "semicolon",
    Series = "series",
    SeriesCreator = "series-creator",
    Software = "software",
    Song = "song",
    SpecialIssue = "special-issue",
    SpecialSection = "special-section",
    Speech = "speech",
    Standard = "standard",
    SubVerbo = "sub-verbo",
    Subdivision = "subdivision",
    Subchapter = "subchapter",
    Subparagraph = "subparagraph",
    Subsection = "subsection",
    Supplement = "supplement",
    Table = "table",
    TelevisionBroadcast = "television-broadcast",
    TelevisionSeries = "television-series",
    TelevisionSeriesEpisode = "television-series-episode",
    Thesis = "thesis",
    Timestamp = "timestamp",
    Title = "title",
    TitleLocator = "title-locator",
    Translator = "translator",
    Treaty = "treaty",
    Verse = "verse",
    Version = "version",
    Video = "video",
    Volume = "volume",
    Webpage = "webpage",
    WorkingPaper = "working-paper",
}
}

impl Term {
    /// Finds the term for the label of a locator. Some labels had other names
    /// in earlier versions of CSL or differ from the item type or variable of
    /// the same name.
    pub fn locator(text: &str) -> Option<Self> {
        match text {
            "sub verbo" => Some(Self::SubVerbo),
            "article" => Some(Self::ArticleLocator),
            "title" => Some(Self::TitleLocator),
            _ => Self::parse(text),
        }
    }
}

impl Variable {
    /// The term that names a variable, which has the same text.
    pub fn term(self) -> Option<Term> {
        const TERMS: [Option<Term>; Variable::ALL.len()] = {
            let mut terms = [None; Variable::ALL.len()];
            let (mut variable, mut term) = (0, 0);
            while variable < Variable::SORTED.len() && term < Term::SORTED.len() {
                let (a, b) = (Variable::SORTED[variable], Term::SORTED[term]);
                if less(a.0.as_bytes(), b.0.as_bytes()) {
                    variable += 1;
                } else if less(b.0.as_bytes(), a.0.as_bytes()) {
                    term += 1;
                } else {
                    terms[a.1 as usize] = Some(b.1);
                    variable += 1;
                }
            }
            terms
        };
        TERMS.get(self as usize).copied().flatten()
    }
}

words! {
/// The form of a term.
TermForm {
    Long = "long",
    Short = "short",
    Verb = "verb",
    VerbShort = "verb-short",
    Symbol = "symbol",
    /// CSL-M: a label that replaces the whole number.
    Static = "static",
}
}

impl TermForm {
    /// The form to try next if a term is not defined in this one.
    pub fn fallback(self) -> Option<Self> {
        match self {
            Self::Long => None,
            Self::VerbShort => Some(Self::Verb),
            Self::Symbol => Some(Self::Short),
            Self::Short | Self::Verb | Self::Static => Some(Self::Long),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_word_and_nothing_else() {
        for &(text, variable) in Variable::ALL {
            assert_eq!(Variable::parse(text), Some(variable));
            assert_eq!(variable.as_str(), text);
            assert_eq!(variable.term(), Term::parse(text));
        }
        for &(text, term) in Term::ALL {
            assert_eq!(Term::parse(text), Some(term));
        }
        for text in ["", "Author", "author ", "doi", "zzz"] {
            assert_eq!(Variable::parse(text), None, "{text}");
        }
    }

    #[test]
    fn has_no_duplicate_words() {
        assert!(Variable::SORTED.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(ItemType::SORTED.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(Term::SORTED.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn knows_the_kind_of_a_variable() {
        let kinds = [
            "issued",
            "dummy",
            "author",
            "volume",
            "supplement",
            "title",
            "authority",
        ]
        .map(|v| Variable::parse(v).map(Variable::kind));
        use VariableKind::{Date, Names, Number, Text};
        assert_eq!(
            kinds,
            [Date, Names, Names, Number, Number, Text, Text].map(Some)
        );
    }

    #[test]
    fn every_type_and_name_has_a_term() {
        for (text, _) in ItemType::ALL {
            assert!(Term::parse(text).is_some(), "{text}");
        }
    }

    #[test]
    fn keeps_sets_of_types() {
        let mut set = ItemTypes::default();
        set.insert(ItemType::Video);
        assert!(set.contains(ItemType::Video) && !set.contains(ItemType::Book));
    }
}

// Types for reference data in the form of CSL-JSON. They are for the compiler and
// for editors. Data with other names is accepted as well.

/** The type of a reference. */
export type ItemType =
  | "article"
  | "article-journal"
  | "article-magazine"
  | "article-newspaper"
  | "bill"
  | "book"
  | "broadcast"
  | "chapter"
  | "classic"
  | "collection"
  | "dataset"
  | "document"
  | "entry"
  | "entry-dictionary"
  | "entry-encyclopedia"
  | "event"
  | "figure"
  | "graphic"
  | "hearing"
  | "interview"
  | "legal_case"
  | "legislation"
  | "manuscript"
  | "map"
  | "motion_picture"
  | "musical_score"
  | "pamphlet"
  | "paper-conference"
  | "patent"
  | "performance"
  | "periodical"
  | "personal_communication"
  | "post"
  | "post-weblog"
  | "regulation"
  | "report"
  | "review"
  | "review-book"
  | "software"
  | "song"
  | "speech"
  | "standard"
  | "thesis"
  | "treaty"
  | "webpage";

/** A person or an institution. */
export interface Name {
  readonly family?: string;
  readonly given?: string;
  readonly literal?: string;
  readonly suffix?: string;
  readonly "dropping-particle"?: string;
  readonly "non-dropping-particle"?: string;
  readonly [other: string]: unknown;
}

/** A date or a range of dates, such as `{ "date-parts": [[2020, 5, 17]] }`. */
export interface CslDate {
  readonly "date-parts"?: readonly (readonly (number | string)[])[];
  readonly literal?: string;
  readonly raw?: string;
  readonly season?: number | string;
  readonly circa?: boolean | number | string;
  readonly [other: string]: unknown;
}

/** A reference with the names of CSL-JSON. */
export interface Reference {
  readonly id: number | string;
  readonly type?: ItemType;
  readonly abstract?: string;
  readonly annote?: string;
  readonly archive?: string;
  readonly archive_collection?: string;
  readonly archive_location?: string;
  readonly "archive-place"?: string;
  readonly authority?: string;
  readonly "call-number"?: string;
  readonly "citation-key"?: string;
  readonly "citation-label"?: string;
  readonly "collection-title"?: string;
  readonly "container-title"?: string;
  readonly "container-title-short"?: string;
  readonly dimensions?: string;
  readonly division?: string;
  readonly DOI?: string;
  readonly "event-title"?: string;
  readonly "event-place"?: string;
  readonly genre?: string;
  readonly ISBN?: string;
  readonly ISSN?: string;
  readonly jurisdiction?: string;
  readonly keyword?: string;
  readonly language?: string;
  readonly license?: string;
  readonly medium?: string;
  readonly note?: string;
  readonly "original-publisher"?: string;
  readonly "original-publisher-place"?: string;
  readonly "original-title"?: string;
  readonly "part-title"?: string;
  readonly PMCID?: string;
  readonly PMID?: string;
  readonly publisher?: string;
  readonly "publisher-place"?: string;
  readonly references?: string;
  readonly "reviewed-genre"?: string;
  readonly "reviewed-title"?: string;
  readonly scale?: string;
  readonly source?: string;
  readonly status?: string;
  readonly title?: string;
  readonly "title-short"?: string;
  readonly URL?: string;
  readonly version?: string;
  readonly "volume-title"?: string;
  readonly "year-suffix"?: string;
  readonly "chapter-number"?: number | string;
  readonly "collection-number"?: number | string;
  readonly edition?: number | string;
  readonly issue?: number | string;
  readonly number?: number | string;
  readonly "number-of-pages"?: number | string;
  readonly "number-of-volumes"?: number | string;
  readonly page?: number | string;
  readonly "page-first"?: number | string;
  readonly "part-number"?: number | string;
  readonly "printing-number"?: number | string;
  readonly section?: number | string;
  readonly "supplement-number"?: number | string;
  readonly volume?: number | string;
  readonly author?: readonly Name[];
  readonly chair?: readonly Name[];
  readonly "collection-editor"?: readonly Name[];
  readonly compiler?: readonly Name[];
  readonly composer?: readonly Name[];
  readonly "container-author"?: readonly Name[];
  readonly contributor?: readonly Name[];
  readonly curator?: readonly Name[];
  readonly director?: readonly Name[];
  readonly editor?: readonly Name[];
  readonly "editorial-director"?: readonly Name[];
  readonly "executive-producer"?: readonly Name[];
  readonly guest?: readonly Name[];
  readonly host?: readonly Name[];
  readonly illustrator?: readonly Name[];
  readonly interviewer?: readonly Name[];
  readonly narrator?: readonly Name[];
  readonly organizer?: readonly Name[];
  readonly "original-author"?: readonly Name[];
  readonly performer?: readonly Name[];
  readonly producer?: readonly Name[];
  readonly recipient?: readonly Name[];
  readonly "reviewed-author"?: readonly Name[];
  readonly "script-writer"?: readonly Name[];
  readonly "series-creator"?: readonly Name[];
  readonly translator?: readonly Name[];
  readonly accessed?: CslDate;
  readonly "available-date"?: CslDate;
  readonly "event-date"?: CslDate;
  readonly issued?: CslDate;
  readonly "original-date"?: CslDate;
  readonly submitted?: CslDate;
  readonly [other: string]: unknown;
}

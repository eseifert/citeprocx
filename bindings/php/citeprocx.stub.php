<?php

/**
 * @generate-class-entries
 * @generate-legacy-arginfo 80200
 * @undocumentable
 */

namespace Citeprocx {
    /** Styles, locales or data that cannot be used. */
    class Exception extends \RuntimeException
    {
        /** The byte of the input at which the error is, if it is known. */
        public readonly ?int $offset;
    }

    /** The input is not well-formed XML or JSON. */
    final class SyntaxException extends Exception
    {
    }

    /** The input is well-formed, but wrong. */
    final class InvalidException extends Exception
    {
    }

    /** The input exceeds one of the limits. */
    final class LimitException extends Exception
    {
    }

    /** The form of all texts of a document. Only HTML is escaped for web pages. */
    enum Format: string
    {
        case Html = "html";
        case Plain = "plain";
        case Latex = "latex";
        case Typst = "typst";
        case Rtf = "rtf";
        case Markdown = "markdown";
        case RestructuredText = "restructuredtext";
        case Runs = "runs";
    }

    /** Where the first field of a bibliography entry stands, such as its number. */
    enum SecondFieldAlign: string
    {
        /** At the margin of the text, with the rest aligned next to it. */
        case Flush = "flush";
        /** In the margin. The rest starts at the margin of the text. */
        case Margin = "margin";
    }

    /** What a cite shows of the authors, or of what the style puts in their place. */
    enum Authors: string
    {
        /** As the style wants it. */
        case Shown = "shown";
        /** They are left out, as in "(1999)", because they stand in the text. */
        case Hidden = "hidden";
        /** Nothing else is shown. For "Doe (1999)", add a second cite with Hidden. */
        case Only = "only";
    }

    /** The language in which the data has a field. */
    enum Version: string
    {
        case Original = "original";
        case Transliteration = "transliteration";
        case Translation = "translation";
    }

    /**
     * A property of a run. StartsPart means that the run is the first one in one of
     * the parts whose names follow, or behind it.
     */
    enum Look: string
    {
        case Italic = "italic";
        case Oblique = "oblique";
        case Bold = "bold";
        case Light = "light";
        case SmallCaps = "small_caps";
        case Underline = "underline";
        case Superscript = "superscript";
        case Subscript = "subscript";
        case StartsPart = "starts_part";
        case Paragraph = "paragraph";
        case LeftMargin = "left_margin";
        case RightInline = "right_inline";
        case Indent = "indent";
    }

    /**
     * The terms, dates and punctuation of a language. It never changes.
     *
     * @strict-properties
     * @not-serializable
     */
    final class Locale
    {
        private function __construct()
        {
        }

        /** Reads a locale file, such as locales-en-US.xml. */
        public static function fromFile(string $path, array $limits = []): Locale
        {
        }

        /** Reads the content of a locale file. */
        public static function parse(string $xml, array $limits = []): Locale
        {
        }

        /** Returns the language, such as "de-AT". */
        public function lang(): ?string
        {
        }
    }

    /**
     * A compiled style. It never changes, so any number of documents can use it.
     *
     * @strict-properties
     * @not-serializable
     */
    final class Style
    {
        private function __construct()
        {
        }

        /** Reads and compiles a style file. */
        public static function fromFile(string $path, array $limits = []): Style
        {
        }

        /** Compiles the content of a style file. */
        public static function parse(string $xml, array $limits = []): Style
        {
        }

        /** Returns the identifier, usually an address. */
        public function id(): string
        {
        }

        /** Returns the name for a list of styles. */
        public function title(): string
        {
        }

        /** Returns the identifier of the style to use instead of this one. */
        public function parent(): ?string
        {
        }

        /** Returns the language that the style is meant for. */
        public function defaultLocale(): ?string
        {
        }

        /** Tells whether citations belong into footnotes or endnotes. */
        public function usesNotes(): bool
        {
        }

        public function hasBibliography(): bool
        {
        }

        /**
         * Tells whether all lines of a bibliography entry but the first are indented.
         * The application lays out the entries, so it has to do this, and also what the
         * next three methods tell.
         */
        public function hangingIndent(): bool
        {
        }

        /** Returns the space between two entries, as a multiple of the height of a line. */
        public function entrySpacing(): int
        {
        }

        /** Returns the distance of the lines, as a multiple of the height of a line. */
        public function lineSpacing(): int
        {
        }

        /** Returns where the first field of an entry stands if it stands apart. */
        public function secondFieldAlign(): ?SecondFieldAlign
        {
        }

        /**
         * Returns problems that do not keep the style from working.
         * @return list<string>
         */
        public function warnings(): array
        {
        }

        /**
         * Returns the languages of the locale files that a document needs, the most
         * important one first. The codes are safe to use in file names.
         * @return list<string>
         */
        public function locales(?string $lang = null): array
        {
        }

        /**
         * CSL-M: returns names of modules that could hold rules for these references.
         * @return list<string>
         */
        public function modules(array|string $references, ?string $lang = null): array
        {
        }

        /**
         * CSL-M: returns a style that also has these modules.
         * @param array<string, string> $modules
         */
        public function withModules(array $modules, array $limits = []): Style
        {
        }
    }

    /** A reference within a citation. */
    final readonly class Cite
    {
        public string $id;
        /** The place in the source, for example a page. */
        public ?string $locator;
        /** The kind of locator, for example "chapter". Pages if it is null. */
        public ?string $label;
        /** The text in front of it. It may contain the same markup as a title. */
        public ?string $prefix;
        public ?string $suffix;
        public Authors $authors;

        public function __construct(
            string $id,
            ?string $locator = null,
            ?string $label = null,
            ?string $prefix = null,
            ?string $suffix = null,
            Authors $authors = Authors::Shown
        ) {
        }
    }

    /** One or more references that are cited at the same place. */
    final readonly class Citation
    {
        /** @var list<Cite|string> */
        public array $cites;
        /** The number of the footnote or endnote, or zero in the text. */
        public int $note;

        public function __construct(array $cites, int $note = 0)
        {
        }
    }

    /** An entry of the bibliography. */
    final readonly class Entry
    {
        public string $id;
        public string $text;
        /**
         * What stands in the left margin, for example "[1] ", without markup. It is
         * empty if the style has no such part, and it is also in the text.
         */
        public string $label;

        public function __construct(string $id, string $text, string $label = "")
        {
        }
    }

    /** A reference as it looks without any others. */
    final readonly class Rendered
    {
        public string $citation;
        /** The entry of the bibliography, or empty if the style has none. */
        public string $text;
        /** The label of the entry. */
        public string $label;

        public function __construct(string $citation, string $text, string $label)
        {
        }
    }

    /** What an update has changed. */
    final readonly class Changes
    {
        /**
         * The new texts of citations by their positions.
         * @var array<int, string>
         */
        public array $citations;
        /**
         * The new texts of entries by their positions.
         * @var array<int, string>
         */
        public array $entries;
        /** Whether entries of the bibliography were added, removed or moved. */
        public bool $order;

        public function __construct(array $citations, array $entries, bool $order)
        {
        }
    }

    /** A piece of text that looks the same everywhere. */
    final readonly class Run
    {
        public string $text;
        /** @var list<Look> */
        public array $looks;
        /** The target of the link to which the run belongs, or empty. */
        public string $link;

        public function __construct(string $text, array $looks, string $link = "")
        {
        }
    }

    /** What is shown of a field that the data has in several languages. */
    final readonly class Versions
    {
        /** The original stands in for a version that the data does not have. */
        public Version $main;
        /**
         * The texts around this further version.
         * @var array|null
         */
        public ?array $original;
        /** @var array|null */
        public ?array $transliteration;
        /** @var array|null */
        public ?array $translation;

        public function __construct(
            Version $main = Version::Original,
            ?array $original = null,
            ?array $transliteration = null,
            ?array $translation = null
        ) {
        }
    }

    /**
     * What a document shows of fields that the data has in several languages. The
     * lists contain tags such as "ja-alalc97", the preferred one first.
     */
    final readonly class Languages
    {
        /** @var list<string> */
        public array $transliterations;
        /** @var list<string> */
        public array $translations;
        /** @var list<string> */
        public array $sorting;
        public ?Versions $persons;
        public ?Versions $institutions;
        public ?Versions $titles;
        public ?Versions $journals;
        public ?Versions $publishers;
        public ?Versions $places;

        public function __construct(
            array $transliterations = [],
            array $translations = [],
            array $sorting = [],
            ?Versions $persons = null,
            ?Versions $institutions = null,
            ?Versions $titles = null,
            ?Versions $journals = null,
            ?Versions $publishers = null,
            ?Versions $places = null
        ) {
        }
    }

    /**
     * The citations and the bibliography of a document. Edits are only collected.
     * The method update renders them, which is necessary before texts are read.
     *
     * @strict-properties
     * @not-serializable
     */
    final class Document implements \Countable, \IteratorAggregate, \ArrayAccess
    {
        /**
         * With links, the variables URL, DOI, PMID and PMCID become links.
         * @param list<Locale> $locales
         */
        public function __construct(
            Style $style,
            array $locales,
            ?string $lang = null,
            Format $format = Format::Html,
            array $limits = [],
            bool $links = false
        ) {
        }

        /** @param list<Locale> $locales */
        public function setStyle(Style $style, array $locales, ?string $lang = null): void
        {
        }

        /** Adds references as arrays with the names of CSL-JSON, or as CSL-JSON. */
        public function addReferences(array|string $references): void
        {
        }

        /** Removes a reference that is no longer cited. */
        public function removeReference(string $id): void
        {
        }

        /**
         * Sets the references that stand in the bibliography without a citation.
         * @param list<string> $ids
         */
        public function setUncited(array $ids): void
        {
        }

        /** Sets short forms for titles, places, institutions and numbers. */
        public function setAbbreviations(array|string $lists): void
        {
        }

        public function setLanguages(Languages $languages): void
        {
        }

        /** Adds a citation at the end. */
        public function add(Citation|Cite|array|string $citation, ?int $note = null): void
        {
        }

        /** Adds a citation in front of the one with this index. */
        public function insert(
            int $index,
            Citation|Cite|array|string $citation,
            ?int $note = null
        ): void {
        }

        /** Puts another citation at the place of the one with this index. */
        public function replace(
            int $index,
            Citation|Cite|array|string $citation,
            ?int $note = null
        ): void {
        }

        public function remove(int $index): void
        {
        }

        /** Moves a citation, so that it has the index $to afterwards. */
        public function move(int $from, int $to): void
        {
        }

        /** Changes the number of the note in which a citation stands. */
        public function setNote(int $index, int $note): void
        {
        }

        /** Renders everything that has changed since the last update. */
        public function update(): Changes
        {
        }

        /** Returns the text of a citation. */
        public function citation(int $index): string
        {
        }

        /**
         * Returns the texts of all citations.
         * @return list<string>
         */
        public function citations(): array
        {
        }

        /**
         * Returns the entries, or none if the style has no bibliography.
         * @return list<Entry>
         */
        public function bibliography(): array
        {
        }

        /** Renders a citation without adding it, for example for a preview. */
        public function render(Citation|Cite|array|string $citation, ?int $note = null): string
        {
        }

        /**
         * Renders each reference as if it were the only one in a document, for example
         * for the results of a search. The document does not get the references, and
         * those that it has make no difference.
         *
         * One that exceeds a limit has a LimitException in its place, which is returned
         * and not thrown.
         * @return list<Rendered|LimitException>
         */
        public function renderEach(array|string $references): array
        {
        }

        public function count(): int
        {
        }

        public function getIterator(): \Iterator
        {
        }

        /** @param int $offset */
        public function offsetExists(mixed $offset): bool
        {
        }

        /** @param int $offset */
        public function offsetGet(mixed $offset): string
        {
        }

        /**
         * @param int|null $offset
         * @param Citation|Cite|array|string $value
         */
        public function offsetSet(mixed $offset, mixed $value): void
        {
        }

        /** Always fails, because the citations behind it would get other numbers. */
        public function offsetUnset(mixed $offset): void
        {
        }
    }

    /**
     * Renders a bibliography with all of these references.
     * @param list<Locale> $locales
     * @return list<Entry>
     */
    function render_bibliography(
        Style $style,
        array|string $references,
        array $locales,
        ?string $lang = null,
        Format $format = Format::Html,
        array $limits = [],
        bool $links = false
    ): array {
    }

    /**
     * Takes a text of a document with the format Runs apart.
     * @return list<Run>
     */
    function parse_runs(string $text): array
    {
    }
}

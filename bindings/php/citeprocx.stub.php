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
}

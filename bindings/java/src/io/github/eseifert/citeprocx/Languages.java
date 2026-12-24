package io.github.eseifert.citeprocx;

import java.lang.foreign.MemorySegment;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

/**
 * What a document shows of fields that the data has in several languages, as in the {@code multi}
 * objects of Jurism. The lists contain tags such as {@code "ja-alalc97"} or {@code "en"}, the
 * preferred one first.
 *
 * @param transliterations the preferred transliterations
 * @param translations the preferred translations
 * @param sorting the versions by which references are sorted instead of the original
 * @param shown the versions that are shown, by the kind of field; those that are missing show the
 *     original
 */
public record Languages(
        List<String> transliterations,
        List<String> translations,
        List<String> sorting,
        Map<Field, Versions> shown) {

    /** The language of a field. */
    public enum Version {
        /** The original. */
        ORIGINAL,
        /** The original in another script. */
        TRANSLITERATION,
        /** A translation. */
        TRANSLATION
    }

    /** Fields for which the same versions are shown. */
    public enum Field {
        /** Names of persons. */
        PERSONS,
        /** Names of institutions. */
        INSTITUTIONS,
        /** Titles of works, series and events, and genres and media. */
        TITLES,
        /** Titles of journals and other containers, and names of archives. */
        JOURNALS,
        /** Publishers. */
        PUBLISHERS,
        /** Places of publishers, events and archives, and jurisdictions. */
        PLACES
    }

    /**
     * The texts around a further version.
     *
     * @param prefix the text in front of it, such as {@code " ["}
     * @param suffix the text behind it, such as {@code "]"}
     */
    public record Around(String prefix, String suffix) {}

    /**
     * What is shown of a field.
     *
     * @param main the version in the first place; the original stands in for one that the data does
     *     not have
     * @param further versions behind it
     */
    public record Versions(Version main, Map<Version, Around> further) {
        /** Copies the map. */
        public Versions {
            further = Map.copyOf(further);
        }
    }

    /** Copies everything. */
    public Languages {
        transliterations = List.copyOf(transliterations);
        translations = List.copyOf(translations);
        sorting = List.copyOf(sorting);
        shown = Map.copyOf(shown);
    }

    /** Runs something with a handle for these languages. */
    void with(Consumer<MemorySegment> body) {
        MemorySegment handle = Library.pointer(Library.LANGUAGES_NEW);
        try (var call = new Library.Call()) {
            add(call, handle, 1, transliterations);
            add(call, handle, 2, translations);
            add(call, handle, 3, sorting);
            shown.forEach((field, versions) -> {
                call.run(
                        Library.LANGUAGES_SET_MAIN,
                        handle,
                        field.ordinal(),
                        versions.main().ordinal());
                versions.further().forEach((version, a) -> show(call, handle, field, version, a));
            });
            body.accept(handle);
        } finally {
            Library.call(Library.LANGUAGES_FREE, handle);
        }
    }

    private static void add(
            Library.Call call, MemorySegment handle, int version, List<String> tags) {
        for (String tag : tags) {
            byte[] raw = Library.utf8(tag);
            call.run(Library.LANGUAGES_ADD, handle, version, call.pass(raw), (long) raw.length);
        }
    }

    private static void show(
            Library.Call call, MemorySegment handle, Field field, Version version, Around around) {
        byte[] prefix = Library.utf8(around.prefix());
        byte[] suffix = Library.utf8(around.suffix());
        call.run(
                Library.LANGUAGES_SHOW,
                handle,
                field.ordinal(),
                version.ordinal(),
                call.pass(prefix),
                (long) prefix.length,
                call.pass(suffix),
                (long) suffix.length);
    }
}

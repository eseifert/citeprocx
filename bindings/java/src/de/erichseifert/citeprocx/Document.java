package de.erichseifert.citeprocx;

import java.lang.foreign.MemorySegment;
import java.lang.ref.Cleaner;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.BiFunction;
import java.util.function.Function;

/**
 * The citations and the bibliography of a document.
 *
 * <p>Edits are cheap and only collected. {@link #update} renders them and tells which texts are
 * new. Reading a text before that is an error, because it could be out of date.
 *
 * <p>A document has memory outside of the heap, so close it when it is no longer needed. Several
 * threads can use it, but only one at a time makes progress. All methods throw an {@link
 * IllegalStateException} if the document is closed.
 */
public final class Document implements AutoCloseable {
    private static final Cleaner CLEANER = Cleaner.create();

    private final ReentrantLock lock = new ReentrantLock();
    private final Cleaner.Cleanable cleanable;
    private MemorySegment handle;
    private boolean isPending;

    private Document(Builder options) {
        MemorySegment made =
                Limit.with(
                        options.limits,
                        limits -> {
                            byte[] lang = Library.utf8(options.lang);
                            List<MemorySegment> locales =
                                    checked(
                                            options.style,
                                            options.locales.apply(options.style, options.lang),
                                            options.lang);
                            try (var call = new Library.Call()) {
                                return call.make(
                                        Library.DOCUMENT_NEW,
                                        options.style.handle,
                                        call.pass(lang),
                                        (long) lang.length,
                                        call.passPointers(locales),
                                        (long) locales.size(),
                                        options.format.ordinal(),
                                        limits);
                            }
                        });
        handle = made;
        cleanable = CLEANER.register(this, () -> Library.call(Library.DOCUMENT_FREE, made));
        if (options.links) {
            use(call -> {
                call.run(Library.DOCUMENT_SET_LINKS, handle, true);
                return null;
            });
        }
    }

    /** Checks the locales and returns their handles. */
    private static List<MemorySegment> checked(
            Style style, Collection<? extends Locale> locales, String lang) {
        List<String> wanted = style.locales(lang);
        if (locales.stream().noneMatch(l -> l.lang().filter(wanted::contains).isPresent())) {
            throw new CiteprocException(
                    "none of the locales "
                            + String.join(", ", wanted)
                            + " was given; load their files, or add the library citeprocx-locales"
                            + " and use Locales::forStyle",
                    CiteprocException.Kind.INVALID,
                    -1);
        }
        return locales.stream().map(locale -> locale.handle).toList();
    }

    /**
     * Starts a document. The locales have to be given.
     *
     * @param style the style
     * @return a builder
     */
    public static Builder builder(Style style) {
        return new Builder(style);
    }

    /** Collects the options of a document. */
    public static final class Builder {
        private final Style style;
        private BiFunction<? super Style, ? super String, ? extends Collection<Locale>> locales =
                (style, lang) -> List.of();
        private String lang = "";
        private Format format = Format.HTML;
        private boolean links;
        private Map<Limit, Long> limits = Map.of();

        private Builder(Style style) {
            this.style = Objects.requireNonNull(style);
        }

        /**
         * Sets the locales that {@link Style#locales} lists, in any order. They have to be made for
         * the same language as that of the document, or the terms come out in another one.
         *
         * @param locales the locales
         * @return this builder
         */
        public Builder locales(Collection<Locale> locales) {
            List<Locale> copy = List.copyOf(locales);
            return locales((style, lang) -> copy);
        }

        /**
         * Sets a function that finds the locales, such as {@code Locales::forStyle}. It gets the
         * style and the language of the document, which is empty for that of the style.
         *
         * @param locales the function
         * @return this builder
         */
        public Builder locales(
                BiFunction<? super Style, ? super String, ? extends Collection<Locale>> locales) {
            this.locales = Objects.requireNonNull(locales);
            return this;
        }

        /**
         * Sets the language of the document. By default, it is that of the style.
         *
         * @param lang a language such as {@code "de-AT"}
         * @return this builder
         */
        public Builder lang(String lang) {
            this.lang = Objects.requireNonNull(lang);
            return this;
        }

        /**
         * Sets the form of all texts. By default, it is {@link Format#HTML}.
         *
         * @param format the format
         * @return this builder
         */
        public Builder format(Format format) {
            this.format = Objects.requireNonNull(format);
            return this;
        }

        /**
         * Sets whether the variables {@code URL}, {@code DOI}, {@code PMID} and {@code PMCID}
         * become links. By default, they do not.
         *
         * @param links whether to make links
         * @return this builder
         */
        public Builder links(boolean links) {
            this.links = links;
            return this;
        }

        /**
         * Changes bounds for untrusted input.
         *
         * @param limits bounds that differ from the defaults
         * @return this builder
         */
        public Builder limits(Map<Limit, Long> limits) {
            this.limits = Map.copyOf(limits);
            return this;
        }

        /**
         * Makes an empty document.
         *
         * @return the document
         */
        public Document build() {
            return new Document(this);
        }

        /**
         * Renders a bibliography with all of these references, without a document of its own.
         *
         * @param references the references
         * @return the entries
         */
        public List<Entry> renderBibliography(References references) {
            try (Document document = build()) {
                document.addReferences(references);
                document.setUncited(references.ids());
                document.update();
                return document.bibliography();
            }
        }
    }

    /** Frees the document. Closing it again has no effect. */
    @Override
    public void close() {
        lock.lock();
        try {
            handle = null;
            cleanable.clean();
        } finally {
            lock.unlock();
        }
    }

    /** Runs something while no other thread can use the document. */
    private <T> T use(Function<Library.Call, T> body) {
        lock.lock();
        try (var call = new Library.Call()) {
            if (handle == null) {
                throw new IllegalStateException("the document is closed");
            }
            return body.apply(call);
        } finally {
            lock.unlock();
            // Until here, the cleaner must not free the handle.
            java.lang.ref.Reference.reachabilityFence(this);
        }
    }

    private <T> T read(Function<Library.Call, T> body) {
        return use(call -> {
            if (isPending) {
                throw new IllegalStateException(
                        "the document has edits, call update() to render them");
            }
            return body.apply(call);
        });
    }

    /** Calls a function that edits the document. */
    private void edit(Function<Library.Call, Object[]> values, Library.Function function) {
        use(call -> {
            call.run(function, values.apply(call));
            isPending = true;
            return null;
        });
    }

    private long check(int index, int extra) {
        return Objects.checkIndex((long) index, count() + extra);
    }

    private static Object[] values(Object... values) {
        return values;
    }

    /**
     * Changes the style, but keeps everything else.
     *
     * @param style the new style
     * @param locales the locales that it needs
     */
    public void setStyle(Style style, Collection<Locale> locales) {
        setStyle(style, locales, "");
    }

    /**
     * Changes the style and the language, but keeps everything else.
     *
     * @param style the new style
     * @param locales a function that finds the locales, such as {@code Locales::forStyle}
     * @param lang the new language, or an empty text for that of the style
     */
    public void setStyle(
            Style style,
            BiFunction<? super Style, ? super String, ? extends Collection<Locale>> locales,
            String lang) {
        setStyle(style, locales.apply(style, lang), lang);
    }

    /**
     * Changes the style and the language, but keeps everything else.
     *
     * @param style the new style
     * @param locales the locales that it needs in this language
     * @param lang the new language, or an empty text for that of the style
     */
    public void setStyle(Style style, Collection<Locale> locales, String lang) {
        List<MemorySegment> handles = checked(style, locales, lang);
        byte[] raw = Library.utf8(lang);
        edit(
                call ->
                        values(
                                handle,
                                style.handle,
                                call.pass(raw),
                                (long) raw.length,
                                call.passPointers(handles),
                                (long) handles.size()),
                Library.DOCUMENT_SET_STYLE);
    }

    /**
     * Adds references. One with a known id replaces the old one. They only appear in the
     * bibliography if they are cited or listed as uncited.
     *
     * @param references the references
     */
    public void addReferences(References references) {
        edit(call -> values(handle, references.handle), Library.DOCUMENT_ADD_REFERENCES);
    }

    /**
     * Adds references that a program made.
     *
     * @param references the references
     */
    public void addReferences(Reference... references) {
        addReferences(References.of(references));
    }

    /**
     * Removes a reference that is no longer cited.
     *
     * @param id the id of the reference
     */
    public void removeReference(String id) {
        byte[] raw = Library.utf8(id);
        edit(
                call -> values(handle, call.pass(raw), (long) raw.length),
                Library.DOCUMENT_REMOVE_REFERENCE);
    }

    /**
     * Sets the references that stand in the bibliography without a citation.
     *
     * @param ids the ids of the references
     */
    public void setUncited(Collection<String> ids) {
        List<byte[]> texts = ids.stream().map(Library::utf8).toList();
        edit(
                call -> {
                    List<MemorySegment> starts = new ArrayList<>(texts.size());
                    texts.forEach(text -> starts.add(call.pass(text)));
                    long[] sizes = texts.stream().mapToLong(text -> text.length).toArray();
                    return values(
                            handle,
                            call.passPointers(starts),
                            call.passSizes(sizes),
                            (long) sizes.length);
                },
                Library.DOCUMENT_SET_UNCITED);
    }

    /**
     * Sets short forms for titles, places, institutions and numbers.
     *
     * @param lists a map for each jurisdiction and one with the name {@code "default"} for all
     *     others, which contain the short forms by the kind of text, such as {@code
     *     "container-title"}, and by the long form
     */
    public void setAbbreviations(Map<String, Map<String, Map<String, String>>> lists) {
        byte[] json = Json.write(lists);
        edit(
                call -> values(handle, call.pass(json), (long) json.length),
                Library.DOCUMENT_SET_ABBREVIATIONS);
    }

    /**
     * Sets what is shown of fields that the data has in several languages.
     *
     * @param languages the languages
     */
    public void setLanguages(Languages languages) {
        languages.with(raw -> edit(call -> values(handle, raw), Library.DOCUMENT_SET_LANGUAGES));
    }

    /**
     * Returns the number of citations.
     *
     * @return the number
     */
    public int size() {
        return use(call -> Math.toIntExact(count()));
    }

    private long count() {
        return (long) Library.call(Library.DOCUMENT_CITATION_COUNT, handle);
    }

    /**
     * Adds a citation at the end.
     *
     * @param citation the citation
     */
    public void add(Citation citation) {
        citation.with(raw -> {
            edit(call -> values(handle, raw), Library.DOCUMENT_PUSH_CITATION);
            return null;
        });
    }

    /**
     * Adds a citation in front of another one.
     *
     * @param index the index of the other citation, or {@link #size} for the end
     * @param citation the citation
     * @throws IndexOutOfBoundsException if there is no such place
     */
    public void insert(int index, Citation citation) {
        citation.with(raw -> {
            edit(call -> values(handle, check(index, 1), raw), Library.DOCUMENT_INSERT_CITATION);
            return null;
        });
    }

    /**
     * Puts another citation at the place of one.
     *
     * @param index the index of the old citation
     * @param citation the new citation
     * @throws IndexOutOfBoundsException if there is no such citation
     */
    public void set(int index, Citation citation) {
        citation.with(raw -> {
            edit(call -> values(handle, check(index, 0), raw), Library.DOCUMENT_REPLACE_CITATION);
            return null;
        });
    }

    /**
     * Removes a citation.
     *
     * @param index the index of the citation
     * @throws IndexOutOfBoundsException if there is no such citation
     */
    public void remove(int index) {
        edit(call -> values(handle, check(index, 0)), Library.DOCUMENT_REMOVE_CITATION);
    }

    /**
     * Moves a citation.
     *
     * @param from the index of the citation
     * @param to its index afterwards
     * @throws IndexOutOfBoundsException if there are no such citations
     */
    public void move(int from, int to) {
        edit(call -> values(handle, check(from, 0), check(to, 0)), Library.DOCUMENT_MOVE_CITATION);
    }

    /**
     * Changes the number of the note in which a citation stands.
     *
     * @param index the index of the citation
     * @param note the number of the note, or zero in the text
     * @throws IndexOutOfBoundsException if there is no such citation
     */
    public void setNote(int index, long note) {
        Citation.checkNote(note);
        edit(call -> values(handle, check(index, 0), (int) note), Library.DOCUMENT_SET_NOTE);
    }

    /**
     * Renders everything that has changed since the last update. If one citation or entry exceeds a
     * limit, the message names it. The document can be used again after the cause is corrected.
     *
     * @return the new texts
     */
    public Changes update() {
        return use(call -> {
            MemorySegment raw = call.make(Library.DOCUMENT_UPDATE, handle);
            isPending = false;
            try {
                return new Changes(
                        changes(
                                call.positions(Library.CHANGES_CITATIONS, raw),
                                Library.pointer(Library.CHANGES_CITATION_TEXTS, raw)),
                        changes(
                                call.positions(Library.CHANGES_ENTRIES, raw),
                                Library.pointer(Library.CHANGES_ENTRY_TEXTS, raw)),
                        Library.test(Library.CHANGES_ORDER, raw));
            } finally {
                Library.call(Library.CHANGES_FREE, raw);
            }
        });
    }

    private static List<Changes.Change> changes(long[] positions, MemorySegment list) {
        List<String> texts = Library.texts(list);
        List<Changes.Change> changes = new ArrayList<>(positions.length);
        for (int i = 0; i < positions.length; i++) {
            changes.add(new Changes.Change(Math.toIntExact(positions[i]), texts.get(i)));
        }
        return changes;
    }

    /**
     * Returns the text of a citation.
     *
     * @param index the index of the citation
     * @return the text
     * @throws IndexOutOfBoundsException if there is no such citation
     */
    public String citation(int index) {
        return read(call -> call.text(Library.DOCUMENT_CITATION, handle, check(index, 0)));
    }

    /**
     * Returns the texts of all citations.
     *
     * @return the texts
     */
    public List<String> citations() {
        return read(call -> Library.take(call.make(Library.DOCUMENT_CITATIONS, handle)));
    }

    /**
     * Returns the bibliography.
     *
     * @return the entries, or none if the style has no bibliography
     */
    public List<Entry> bibliography() {
        return read(call -> {
            var lists = call.lists(2, Library.DOCUMENT_BIBLIOGRAPHY, handle);
            var ids = lists.get(0);
            var texts = lists.get(1);
            var labels = Library.take(call.make(Library.DOCUMENT_LABELS, handle));
            List<Entry> entries = new ArrayList<>(ids.size());
            for (int i = 0; i < ids.size(); i++) {
                entries.add(new Entry(ids.get(i), texts.get(i), labels.get(i)));
            }
            return java.util.Collections.unmodifiableList(entries);
        });
    }

    /**
     * Renders a citation without adding it, for example for a preview. The references must belong
     * to the bibliography since the last update.
     *
     * @param citation the citation
     * @return its text
     */
    public String render(Citation citation) {
        return citation.with(raw ->
                read(call ->
                        Library.take(call.make(Library.DOCUMENT_RENDER_CITATION, handle, raw))
                                .getFirst()));
    }

    /**
     * Renders each reference as if it were the only one in a document. This is for lists whose
     * items stand on their own, such as the results of a search. The document does not get the
     * references, and those that it has make no difference.
     *
     * <p>One that exceeds a limit has a {@link CiteprocException} in its place, which is returned
     * and not thrown.
     *
     * @param references the references
     * @return the texts of each of them, in the same order
     */
    public List<RenderResult> renderEach(References references) {
        return use(call -> {
            var lists = call.lists(4, Library.DOCUMENT_RENDER_EACH, handle, references.handle);
            var citations = lists.get(0);
            var texts = lists.get(1);
            var labels = lists.get(2);
            var errors = lists.get(3);
            List<RenderResult> all = new ArrayList<>(citations.size());
            for (int i = 0; i < citations.size(); i++) {
                all.add(
                        errors.get(i).isEmpty()
                                ? new Rendered(citations.get(i), texts.get(i), labels.get(i))
                                : new CiteprocException(
                                        errors.get(i), CiteprocException.Kind.LIMIT, -1));
            }
            return java.util.Collections.unmodifiableList(all);
        });
    }
}

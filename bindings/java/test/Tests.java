import de.erichseifert.citeprocx.Changes.Change;
import de.erichseifert.citeprocx.Citation;
import de.erichseifert.citeprocx.Cite;
import de.erichseifert.citeprocx.CiteprocException;
import de.erichseifert.citeprocx.Document;
import de.erichseifert.citeprocx.Entry;
import de.erichseifert.citeprocx.Format;
import de.erichseifert.citeprocx.Limit;
import de.erichseifert.citeprocx.Locale;
import de.erichseifert.citeprocx.Name;
import de.erichseifert.citeprocx.Reference;
import de.erichseifert.citeprocx.References;
import de.erichseifert.citeprocx.Rendered;
import de.erichseifert.citeprocx.Run;
import de.erichseifert.citeprocx.SecondFieldAlign;
import de.erichseifert.citeprocx.Style;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalDate;
import java.time.Year;
import java.time.YearMonth;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import java.util.OptionalLong;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.function.BiFunction;

/** What is special about this package. The texts are tested by the cases. */
final class Tests {
    private static final Style STYLE = Style.parse(Cases.file("author-date.csl"));
    private static final List<Locale> LOCALES =
            List.of(Locale.parse(Cases.file("locales-en-US.xml")));
    private static final References REFERENCES = References.parse(Cases.file("references.json"));

    private Tests() {}

    private interface Test {
        void run() throws Exception;
    }

    public static void main(String[] arguments) throws Exception {
        run("cases", Cases::run);
        run("styles", Tests::styles);
        run("layout", Tests::layout);
        run("errors", Tests::errors);
        run("pending edits", Tests::pendingEdits);
        run("links and labels", Tests::linksAndLabels);
        run("references each for itself", Tests::renderEach);
        run("locales for the language of the document", Tests::findLocales);
        run("typed references", Tests::typedReferences);
        run("values", Tests::values);
        run("threads", Tests::threads);
        run("memory", Tests::memory);
    }

    private static void run(String name, Test test) throws Exception {
        long start = System.nanoTime();
        test.run();
        System.out.printf("ok %s (%d ms)%n", name, (System.nanoTime() - start) / 1_000_000);
    }

    static void equal(Object expected, Object actual) {
        if (!Objects.equals(expected, actual)) {
            throw new AssertionError("expected " + expected + "\n     got " + actual);
        }
    }

    private static <E extends Throwable> E fails(Class<E> type, String message, Callable<?> body) {
        try {
            body.call();
        } catch (Throwable e) {
            if (type.isInstance(e) && String.valueOf(e.getMessage()).contains(message)) {
                return type.cast(e);
            }
            throw new AssertionError("unexpected " + e, e);
        }
        throw new AssertionError("no " + type + " with " + message);
    }

    private static Callable<?> action(Test body) {
        return () -> {
            body.run();
            return null;
        };
    }

    private static Document start() {
        Document document = Document.builder(STYLE).locales(LOCALES).format(Format.PLAIN).build();
        document.addReferences(REFERENCES);
        return document;
    }

    private static void styles() throws Exception {
        equal("http://example.org/styles/author-date", STYLE.id());
        equal("Author and date", STYLE.title());
        equal(true, STYLE.parent().isEmpty());
        equal("en-US", STYLE.defaultLocale().orElseThrow());
        equal(List.of(true, false), List.of(STYLE.hasBibliography(), STYLE.usesNotes()));
        equal(List.of(), STYLE.warnings());
        equal(List.of("en-US"), STYLE.locales());
        equal(List.of("de-AT", "de-DE", "en-US"), STYLE.locales("de-AT"));
        Style dependent = Style.load(Cases.CASES.resolve("files/dependent.csl"));
        equal(STYLE.id(), dependent.parent().orElseThrow());
        equal(List.of(), dependent.warnings());
        fails(IllegalArgumentException.class, "only names its parent", dependent::locales);
        equal("en-US", LOCALES.getFirst().lang().orElseThrow());
    }

    private static void layout() throws Exception {
        equal(List.of(true, 1, 1, Optional.empty()), layout(STYLE));
        String numeric = new String(Cases.file("numeric.csl"), StandardCharsets.UTF_8);
        var flush = Style.parse(numeric.getBytes(StandardCharsets.UTF_8));
        equal(List.of(false, 1, 1, Optional.of(SecondFieldAlign.FLUSH)), layout(flush));
        String other =
                numeric.replace("\"flush\"", "\"margin\" entry-spacing='0' line-spacing='2'");
        var margin = Style.parse(other.getBytes(StandardCharsets.UTF_8));
        equal(List.of(false, 0, 2, Optional.of(SecondFieldAlign.MARGIN)), layout(margin));
    }

    private static List<Object> layout(Style style) {
        return List.of(
                style.hangingIndent(),
                style.entrySpacing(),
                style.lineSpacing(),
                style.secondFieldAlign());
    }

    private static void errors() {
        var error = fails(CiteprocException.class, "", () -> Style.parse("<style"));
        equal(CiteprocException.Kind.SYNTAX, error.kind());
        equal(true, error.offset().isPresent());
        byte[] notes = Cases.file("notes.csl");
        var limits = Map.of(Limit.XML_BYTES, 10L);
        error = fails(CiteprocException.class, "", () -> Style.parse(notes, limits));
        equal(CiteprocException.Kind.LIMIT, error.kind());
        var negative = Map.of(Limit.XML_BYTES, -1L);
        fails(IllegalArgumentException.class, "XML_BYTES", () -> Style.parse(notes, negative));
        fails(CiteprocException.class, "en-US", () -> Document.builder(STYLE).build());
        fails(NullPointerException.class, "", () -> Cite.of(null));
        fails(IllegalArgumentException.class, "note", () -> Citation.of("a").inNote(1L << 32));

        Document document = start();
        error =
                fails(
                        CiteprocException.class,
                        "unknown",
                        action(() -> document.add(Citation.of("unknown"))));
        equal(CiteprocException.Kind.INVALID, error.kind());
        equal(OptionalLong.empty(), error.offset());
        Citation doe = Citation.of("doe");
        fails(IndexOutOfBoundsException.class, "1", action(() -> document.insert(1, doe)));
        fails(IndexOutOfBoundsException.class, "-1", action(() -> document.remove(-1)));
        document.close();
        document.close();
        fails(IllegalStateException.class, "closed", document::update);
        fails(IllegalStateException.class, "closed", document::size);
    }

    private static void pendingEdits() {
        try (Document document = start()) {
            fails(IllegalStateException.class, "update()", document::bibliography);
            document.update();
            document.add(Citation.of("doe"));
            fails(IllegalStateException.class, "update()", () -> document.citation(0));
            fails(IllegalStateException.class, "update()", document::citations);
            equal(List.of(new Change(0, "(Doe 2020)")), document.update().citations());
            equal("(Doe 2020, p. 3)", document.render(Citation.of(Cite.of("doe").withPage("3"))));
            // An edit that fails changes nothing.
            fails(CiteprocException.class, "", action(() -> document.add(Citation.of("unknown"))));
            equal("(Doe 2020)", document.citation(0));
            fails(IndexOutOfBoundsException.class, "", () -> document.citation(1));
            document.add(Citation.of(Cite.of("doe").withSuffix("x".repeat(10_000_000))));
            fails(CiteprocException.class, "", document::update);
            fails(IllegalStateException.class, "update()", () -> document.citation(0));
            equal(2, document.size());
        }
    }

    private static void linksAndLabels() {
        // An entry that has blocks of its own has no left margin.
        String xml = new String(Cases.file("numeric.csl"), StandardCharsets.UTF_8);
        xml = xml.replace(" display=\"block\"", "");
        var linked = Style.parse(xml.getBytes(StandardCharsets.UTF_8));
        var references =
                References.ofMaps(
                        List.of(
                                Map.of("id", "a", "type", "book", "title", "a", "DOI", "10.1/a"),
                                Map.of("id", "b", "type", "book", "title", "b", "DOI", "10.1/b")));
        for (String target : List.of("", "https://doi.org/10.1/b")) {
            var options = Document.builder(linked).locales(LOCALES).format(Format.RUNS);
            options.links(!target.isEmpty());
            var entries = options.renderBibliography(references);
            equal(List.of("[1]", "[2]"), entries.stream().map(Entry::label).toList());
            try (Document document = options.build()) {
                var alone = (Rendered) document.renderEach(references).get(1);
                for (String text : List.of(entries.get(1).text(), alone.text())) {
                    var run = Run.parse(text).stream().filter(r -> r.text().equals("10.1/b"));
                    equal(target, run.findFirst().orElseThrow().link());
                }
            }
        }
    }

    private static void findLocales() {
        String xml = new String(Cases.file("locales-en-US.xml"), StandardCharsets.UTF_8);
        var german = Locale.parse(xml.replace("en-US", "de-DE").replace(">and<", ">und<"));
        BiFunction<Style, String, List<Locale>> find =
                (style, lang) -> lang.equals("de-DE") ? List.of(german) : LOCALES;
        var names = List.of(Map.of("family", "Doe"), Map.of("family", "Roe"));
        var references =
                References.ofMaps(
                        List.of(Map.of("id", "a", "type", "book", "title", "A", "author", names)));
        var options = Document.builder(STYLE).locales(find).lang("de-DE");
        var entry = options.renderBibliography(references).getFirst().text();
        equal(true, entry.contains("und Roe"));
        try (Document document = options.build()) {
            document.setStyle(STYLE, find, "");
            var alone = (Rendered) document.renderEach(references).getFirst();
            equal(true, alone.text().contains("and Roe"));
        }
    }

    private static void renderEach() {
        try (Document document = start()) {
            document.add(Citation.of("doe"));
            var each = document.renderEach(REFERENCES);
            // Two works by Doe from 2020 need no letters if they stand alone.
            equal(
                    new Rendered("(Doe 2020)", "Doe, Jane. 2020. On Citations.", ""),
                    each.getFirst());
            equal("(Doe 2020)", ((Rendered) each.get(1)).citation());
            equal(List.of(), document.renderEach(References.of()));
            // The edit from above still waits for its update.
            fails(IllegalStateException.class, "update", () -> document.citation(0));
            document.update();
            document.renderEach(REFERENCES);
            equal(List.of("(Doe 2020)"), document.citations());
            equal(1, document.bibliography().size());
        }
    }

    private static void typedReferences() {
        Reference book =
                Reference.builder("a", "book")
                        .title("A \"Book\" \\ B")
                        .author(Name.of("Beethoven", "Ludwig").withDroppingParticle("van"))
                        .issued(YearMonth.of(2020, 5))
                        .date("accessed", LocalDate.of(2020, 1, 2), LocalDate.of(2020, 1, 3))
                        .build();
        Reference report =
                Reference.builder("b", "report")
                        .set("title", "A Report")
                        .author(Name.institution("An Institute"))
                        .issued(Year.of(-49))
                        .build();
        var builder = Document.builder(STYLE).locales(LOCALES).format(Format.PLAIN);
        equal(
                List.of(
                        new Entry("b", "An Institute. 50. A Report."),
                        new Entry("a", "Beethoven, Ludwig van. 2020. A “Book” \\ B.")),
                builder.renderBibliography(References.of(book, report)));
        Map<String, Object> strange = new HashMap<>();
        strange.put("id", new Object());
        fails(
                IllegalArgumentException.class,
                "no part of CSL-JSON",
                () -> References.ofMaps(List.of(strange)));
        var circle = new ArrayList<Object>();
        circle.add(circle);
        fails(
                IllegalArgumentException.class,
                "too deeply",
                () -> References.ofMaps(List.of(Map.of("id", circle))));
    }

    private static void values() {
        equal(
                List.of(
                        new Run("a", Set.of()),
                        new Run("b", Set.of(Run.Look.ITALIC)),
                        new Run("c", Set.of(Run.Look.ITALIC, Run.Look.BOLD))),
                Run.parse("a\u001bib\u001bbc\u001b/\u001b/"));
        equal(
                new Citation(List.of(new Cite("a", "3", "page", "see ", ".")), 4),
                Citation.of(Cite.of("a").withPage("3").withPrefix("see ").withSuffix("."))
                        .inNote(4));
        var a = Reference.builder("a", "book").title("A").build();
        equal(a, Reference.builder("a", "book").title("A").build());
        equal("Reference{id=a, type=book, title=A}", a.toString());
    }

    private static void threads() throws Exception {
        Document shared = start();
        List<Entry> expected =
                Document.builder(STYLE).locales(LOCALES).renderBibliography(REFERENCES);
        try (var executor = Executors.newVirtualThreadPerTaskExecutor()) {
            List<Future<?>> tasks = new ArrayList<>();
            for (int i = 0; i < 200; i++) {
                tasks.add(
                        executor.submit(() -> {
                            var builder = Document.builder(STYLE).locales(LOCALES);
                            equal(expected, builder.renderBibliography(REFERENCES));
                            shared.add(Citation.of("doe"));
                            shared.update();
                            return null;
                        }));
            }
            for (Future<?> task : tasks) {
                task.get();
            }
        }
        equal(200, shared.size());
        shared.close();
    }

    private static long residentKilobytes() throws Exception {
        Path status = Path.of("/proc/self/status");
        if (!Files.exists(status)) {
            return 0;
        }
        return Files.readAllLines(status, StandardCharsets.UTF_8).stream()
                .filter(line -> line.startsWith("VmRSS:"))
                .mapToLong(line -> Long.parseLong(line.replaceAll("\\D", "")))
                .sum();
    }

    /** Forgotten documents, styles and references are freed after garbage collection. */
    private static void memory() throws Exception {
        byte[] xml = Cases.file("author-date.csl");
        String suffix = "x".repeat(100_000);
        Test work =
                () -> {
                    for (int i = 0; i < 500; i++) {
                        Document document =
                                Document.builder(Style.parse(xml)).locales(LOCALES).build();
                        document.addReferences(References.parse(Cases.file("references.json")));
                        document.add(Citation.of(Cite.of("doe").withSuffix(suffix)));
                        document.update();
                        if (i % 100 == 0) {
                            System.gc();
                            Thread.sleep(20);
                        }
                    }
                };
        work.run();
        work.run();
        long before = residentKilobytes();
        work.run();
        work.run();
        work.run();
        long more = residentKilobytes() - before;
        // Without freeing them, it would be at least 300 MB.
        if (more > 100_000) {
            throw new AssertionError(more + " kB more");
        }
    }
}

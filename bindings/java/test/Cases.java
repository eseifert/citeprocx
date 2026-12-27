import de.erichseifert.citeprocx.Authors;
import de.erichseifert.citeprocx.Changes;
import de.erichseifert.citeprocx.Citation;
import de.erichseifert.citeprocx.Cite;
import de.erichseifert.citeprocx.CiteprocException;
import de.erichseifert.citeprocx.Document;
import de.erichseifert.citeprocx.Format;
import de.erichseifert.citeprocx.Languages;
import de.erichseifert.citeprocx.Limit;
import de.erichseifert.citeprocx.Locale;
import de.erichseifert.citeprocx.References;
import de.erichseifert.citeprocx.RenderResult;
import de.erichseifert.citeprocx.Rendered;
import de.erichseifert.citeprocx.Run;
import de.erichseifert.citeprocx.Style;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Function;
import java.util.stream.Collectors;
import java.util.stream.Stream;

/** Runs the cases that all packages have in common. */
@SuppressWarnings("unchecked") // The cases are JSON of a known form.
final class Cases {
    static final Path CASES = Path.of("../cases");

    private Cases() {}

    static byte[] file(String name) {
        try {
            return Files.readAllBytes(CASES.resolve("files").resolve(name));
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    static void run() throws IOException {
        List<Path> paths;
        try (Stream<Path> files = Files.list(CASES)) {
            paths = files.filter(p -> p.toString().endsWith(".json")).sorted().toList();
        }
        Tests.equal(true, !paths.isEmpty());
        for (Path path : paths) {
            try {
                new Case((Map<String, Object>) Json.parse(Files.readString(path))).run();
            } catch (AssertionError | RuntimeException e) {
                throw new AssertionError(path + ": " + e.getMessage(), e);
            }
        }
    }

    private record Case(Map<String, Object> value) {
        private <T> T get(String name, T missing) {
            return (T) value.getOrDefault(name, missing);
        }

        private References references() {
            return References.parse(file(get("references", "")));
        }

        private Map<Limit, Long> limits() {
            Map<Limit, Long> limits = new EnumMap<>(Limit.class);
            this.<Map<String, Long>>get("limits", Map.of())
                    .forEach((name, limit) -> limits.put(constant(Limit.class, name), limit));
            return limits;
        }

        private Style style(Map<String, Object> from) {
            Style style = Style.parse(file((String) from.get("style")), limits());
            var known = (Map<String, String>) from.getOrDefault("modules", Map.of());
            Map<String, byte[]> modules = new HashMap<>();
            for (String name : style.modules(references(), lang(from))) {
                if (known.containsKey(name)) {
                    modules.put(name, file(known.get(name)));
                }
            }
            return style.withModules(modules, limits());
        }

        private static String lang(Map<String, Object> from) {
            return (String) from.getOrDefault("lang", "");
        }

        private static List<Locale> locales(Map<String, Object> from) {
            return ((List<String>) from.get("locales"))
                    .stream().map(name -> Locale.parse(file(name))).toList();
        }

        void run() {
            String format = get("format", "html").replace("restructured", "restructured_");
            try (Document document =
                    Document.builder(style(value))
                            .locales(locales(value))
                            .lang(lang(value))
                            .format(constant(Format.class, format))
                            .links(get("links", false))
                            .limits(limits())
                            .build()) {
                document.addReferences(references());
                if (value.get("languages") instanceof Map<?, ?> languages) {
                    document.setLanguages(languages((Map<String, Object>) languages));
                }
                if (value.get("abbreviations") instanceof Map<?, ?> lists) {
                    document.setAbbreviations(
                            (Map<String, Map<String, Map<String, String>>>) lists);
                }
                for (var step : this.<List<Map<String, Object>>>get("steps", List.of())) {
                    Object answer;
                    try {
                        answer = act(document, step);
                    } catch (CiteprocException e) {
                        answer = error(e);
                    }
                    Tests.equal(step.get("expect"), answer);
                }
                List<String> texts = new ArrayList<>(document.citations());
                Tests.equal(value.get("citations"), texts);
                var entries = document.bibliography();
                Tests.equal(
                        value.get("bibliography"),
                        entries.stream().map(e -> List.of(e.id(), e.text(), e.label())).toList());
                if (value.containsKey("runs")) {
                    entries.forEach(entry -> texts.add(entry.text()));
                    Tests.equal(value.get("runs"), texts.stream().map(Case::runs).toList());
                }
            }
        }

        private Object act(Document document, Map<String, Object> step) {
            Function<String, Integer> index = name -> Math.toIntExact((Long) step.get(name));
            switch ((String) step.get("do")) {
                case "add_references" ->
                        document.addReferences(
                                References.ofMaps(
                                        (List<Map<String, Object>>) step.get("references")));
                case "remove_reference" -> document.removeReference((String) step.get("id"));
                case "set_uncited" -> document.setUncited((List<String>) step.get("ids"));
                case "append" -> document.add(citation(step.get("citation")));
                case "insert" ->
                        document.insert(index.apply("index"), citation(step.get("citation")));
                case "replace" ->
                        document.set(index.apply("index"), citation(step.get("citation")));
                case "remove" -> document.remove(index.apply("index"));
                case "move" -> document.move(index.apply("from"), index.apply("to"));
                case "set_note" -> document.setNote(index.apply("index"), (Long) step.get("note"));
                case "set_style" -> document.setStyle(style(step), locales(step), lang(step));
                case "render" -> {
                    return Map.of("text", document.render(citation(step.get("citation"))));
                }
                case "render_each" -> {
                    var references = (List<Map<String, Object>>) step.get("references");
                    var each = document.renderEach(References.ofMaps(references)).stream();
                    return Map.of("each", each.map(Case::texts).toList());
                }
                case "update" -> {
                    Changes changes = document.update();
                    return Map.of(
                            "citations", pairs(changes.citations()),
                            "entries", pairs(changes.entries()),
                            "order", changes.order());
                }
                default -> throw new AssertionError("unknown step " + step);
            }
            return null;
        }

        private static Object error(CiteprocException error) {
            return Map.of("error", lower(error.kind()));
        }

        private static Object texts(RenderResult result) {
            return switch (result) {
                case Rendered r -> List.of(r.citation(), r.text(), r.label());
                case CiteprocException e -> error(e);
            };
        }

        private static List<Object> pairs(List<Changes.Change> changes) {
            return changes.stream()
                    .<Object>map(change -> List.of((long) change.index(), change.text()))
                    .toList();
        }

        private static Citation citation(Object value) {
            if (value instanceof Map<?, ?> map && map.containsKey("cites")) {
                Object note = map.get("note");
                return citation(map.get("cites")).inNote(note == null ? 0 : (Long) note);
            }
            List<Object> cites =
                    value instanceof List<?> list ? (List<Object>) list : List.of(value);
            return Citation.of(cites.stream().map(Case::cite).toArray(Cite[]::new));
        }

        private static Cite cite(Object value) {
            if (value instanceof String id) {
                return Cite.of(id);
            }
            var parts = (Map<String, String>) value;
            Function<String, String> part = name -> parts.getOrDefault(name, "");
            return new Cite(
                    parts.get("id"),
                    part.apply("locator"),
                    part.apply("label"),
                    part.apply("prefix"),
                    part.apply("suffix"),
                    constant(Authors.class, parts.getOrDefault("authors", "shown")));
        }

        private static List<Object> runs(String text) {
            return Run.parse(text).stream()
                    .<Object>map(run ->
                            List.of(
                                    run.text(),
                                    run.looks().stream().map(Case::lower).toList(),
                                    run.link()))
                    .toList();
        }

        private static String lower(Enum<?> value) {
            return value.name().toLowerCase(java.util.Locale.ROOT);
        }

        private static <E extends Enum<E>> E constant(Class<E> type, String name) {
            return Enum.valueOf(type, name.toUpperCase(java.util.Locale.ROOT));
        }

        private static Languages languages(Map<String, Object> value) {
            Function<String, List<String>> list =
                    name -> (List<String>) value.getOrDefault(name, List.of());
            Map<Languages.Field, Languages.Versions> shown =
                    Arrays.stream(Languages.Field.values())
                            .filter(field -> value.containsKey(lower(field)))
                            .collect(
                                    Collectors.toMap(
                                            field -> field,
                                            field ->
                                                    versions(
                                                            (Map<String, Object>)
                                                                    value.get(lower(field)))));
            return new Languages(
                    list.apply("transliterations"),
                    list.apply("translations"),
                    list.apply("sorting"),
                    shown);
        }

        private static Languages.Versions versions(Map<String, Object> value) {
            String main = (String) value.getOrDefault("main", "original");
            Map<Languages.Version, Languages.Around> further = new HashMap<>();
            for (Languages.Version version : Languages.Version.values()) {
                if (value.get(lower(version)) instanceof List<?> around) {
                    further.put(
                            version,
                            new Languages.Around(
                                    (String) around.getFirst(), (String) around.getLast()));
                }
            }
            return new Languages.Versions(constant(Languages.Version.class, main), further);
        }
    }
}

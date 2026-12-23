// Adapter for citeproc-java. Protocol: see conformance/adapter/src/lib.rs.
// It only renders whole documents, for the speed comparison.

import de.undercouch.citeproc.CSL;
import de.undercouch.citeproc.ListItemDataProvider;
import de.undercouch.citeproc.csl.CSLCitation;
import de.undercouch.citeproc.csl.CSLItemData;
import de.undercouch.citeproc.helper.json.JsonLexer;
import de.undercouch.citeproc.helper.json.JsonParser;
import de.undercouch.citeproc.helper.json.StringJsonBuilderFactory;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.io.StringReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collection;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;

public class Main {
    @SuppressWarnings("unchecked")
    private static List<Map<String, Object>> list(Object value) {
        return new ArrayList<>((Collection<Map<String, Object>>) value);
    }

    private static Map<String, Object> render(Map<String, Object> job, Path locales)
            throws IOException {
        if (!"document".equals(job.get("work"))) {
            throw new IllegalArgumentException("unsupported: " + job.get("work"));
        }
        CSLItemData[] items = list(job.get("items")).stream()
                .map(CSLItemData::fromJson).toArray(CSLItemData[]::new);
        CSL csl = new CSL(new ListItemDataProvider(items), lang -> {
            try {
                return Files.readString(locales.resolve("locales-" + lang + ".xml"));
            } catch (IOException e) {
                throw new IllegalArgumentException(e);
            }
        }, null, (String) job.get("style"), "en-US");
        csl.setOutputFormat("html");
        csl.registerCitationItems(Stream.of(items).map(CSLItemData::getId).toList());
        List<String> texts = new ArrayList<>();
        for (Map<String, Object> citation : list(job.get("citations"))) {
            // The new citation comes last, behind earlier ones that changed. Their
            // indexes are wrong in version 3.3.0, so they are left alone.
            texts.add(csl.makeCitation(CSLCitation.fromJson(citation)).getLast().getText());
        }
        Map<String, Object> answer = new LinkedHashMap<>();
        answer.put("bibliography", csl.makeBibliography().makeString());
        answer.put("citations", texts.toArray(String[]::new));
        return answer;
    }

    public static void main(String[] args) throws IOException {
        Path locales = Path.of(args[0]);
        var in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        var out = new PrintStream(System.out, true, StandardCharsets.UTF_8);
        for (String line = in.readLine(); line != null; line = in.readLine()) {
            Map<String, Object> answer;
            try {
                var job = new JsonParser(new JsonLexer(new StringReader(line))).parseObject();
                long start = System.nanoTime();
                answer = render(job, locales);
                answer.put("elapsed_us", (System.nanoTime() - start) / 1000);
            } catch (Exception | StackOverflowError | OutOfMemoryError e) {
                answer = new LinkedHashMap<>(Map.of("error", String.valueOf(e)));
            }
            var json = new StringJsonBuilderFactory().createJsonBuilder();
            answer.forEach(json::add);
            out.println(json.build());
        }
    }
}

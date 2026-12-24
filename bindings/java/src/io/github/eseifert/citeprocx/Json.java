package io.github.eseifert.citeprocx;

import java.util.Collection;
import java.util.Map;

/** Writes JSON, for which Java has no class. */
final class Json {
    /** The library allows less. */
    private static final int DEEPEST = 200;

    private final StringBuilder out = new StringBuilder();

    private Json() {}

    static byte[] write(Object value) {
        Json json = new Json();
        json.value(value, 0);
        return Library.utf8(json.out.toString());
    }

    private void value(Object value, int depth) {
        if (depth > DEEPEST) {
            throw new IllegalArgumentException("the data is nested too deeply");
        }
        switch (value) {
            case null -> out.append("null");
            case CharSequence text -> string(text);
            case Boolean bool -> out.append(bool);
            case Double d when !Double.isFinite(d) -> throw unknown(value);
            case Float f when !Float.isFinite(f) -> throw unknown(value);
            case Number number -> out.append(number);
            case Map<?, ?> map -> {
                char separator = '{';
                for (Map.Entry<?, ?> entry : map.entrySet()) {
                    out.append(separator);
                    string(String.valueOf(entry.getKey()));
                    out.append(':');
                    value(entry.getValue(), depth + 1);
                    separator = ',';
                }
                out.append(separator == '{' ? "{}" : "}");
            }
            case Collection<?> list -> {
                char separator = '[';
                for (Object element : list) {
                    out.append(separator);
                    value(element, depth + 1);
                    separator = ',';
                }
                out.append(separator == '[' ? "[]" : "]");
            }
            default -> throw unknown(value);
        }
    }

    private static IllegalArgumentException unknown(Object value) {
        return new IllegalArgumentException(value.getClass() + " is no part of CSL-JSON: " + value);
    }

    private void string(CharSequence text) {
        out.append('"');
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '"' || c == '\\') {
                out.append('\\').append(c);
            } else if (c < ' ') {
                out.append(String.format("\\u%04x", (int) c));
            } else {
                out.append(c);
            }
        }
        out.append('"');
    }
}

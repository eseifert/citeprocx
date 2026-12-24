package io.github.eseifert.citeprocx;

import java.time.temporal.ChronoField;
import java.time.temporal.TemporalAccessor;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/**
 * A source with the variables of CSL, such as {@code "container-title"}. Use {@link
 * References#parse} for data that already is CSL-JSON.
 */
public final class Reference {
    private final Map<String, Object> variables;

    private Reference(Map<String, Object> variables) {
        this.variables = variables;
    }

    /**
     * Starts a reference.
     *
     * @param id the name by which it is cited
     * @param type the type of CSL, such as {@code "book"} or {@code "article-journal"}
     * @return a builder
     */
    public static Builder builder(String id, String type) {
        return new Builder(id, type);
    }

    /**
     * Returns the name by which it is cited.
     *
     * @return the name
     */
    public String id() {
        return (String) variables.get("id");
    }

    Map<String, Object> toMap() {
        return variables;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Reference r && variables.equals(r.variables);
    }

    @Override
    public int hashCode() {
        return variables.hashCode();
    }

    @Override
    public String toString() {
        return "Reference" + variables;
    }

    /** Collects the variables of a reference. */
    public static final class Builder {
        private final Map<String, Object> variables = new LinkedHashMap<>();

        private Builder(String id, String type) {
            variables.put("id", Objects.requireNonNull(id));
            variables.put("type", Objects.requireNonNull(type));
        }

        /**
         * Sets a variable that contains text or a number.
         *
         * @param variable the name, such as {@code "publisher"}
         * @param value the value, which can contain simple HTML tags such as {@code <i>}
         * @return this builder
         */
        public Builder set(String variable, String value) {
            variables.put(Objects.requireNonNull(variable), Objects.requireNonNull(value));
            return this;
        }

        /**
         * Sets a variable that contains names, such as {@code "editor"}.
         *
         * @param variable the name of the variable
         * @param names the persons and institutions
         * @return this builder
         */
        public Builder names(String variable, Name... names) {
            Objects.requireNonNull(variable);
            variables.put(variable, Arrays.stream(names).map(Name::toMap).toList());
            return this;
        }

        /**
         * Sets a variable that contains a date.
         *
         * @param variable the name of the variable, such as {@code "accessed"}
         * @param date a year, a month or a day, for example a {@link java.time.LocalDate} or a
         *     {@link java.time.Year}
         * @return this builder
         */
        public Builder date(String variable, TemporalAccessor date) {
            return parts(variable, List.of(numbers(date)));
        }

        /**
         * Sets a variable that contains a range of dates.
         *
         * @param variable the name of the variable, such as {@code "event-date"}
         * @param start the first date
         * @param end the last date
         * @return this builder
         */
        public Builder date(String variable, TemporalAccessor start, TemporalAccessor end) {
            return parts(variable, List.of(numbers(start), numbers(end)));
        }

        private Builder parts(String variable, List<List<Integer>> parts) {
            variables.put(Objects.requireNonNull(variable), Map.of("date-parts", parts));
            return this;
        }

        private static List<Integer> numbers(TemporalAccessor date) {
            List<Integer> numbers = new ArrayList<>();
            // Years before the common era are negative in CSL, and there is no year zero.
            int year = date.get(ChronoField.YEAR);
            numbers.add(year > 0 ? year : year - 1);
            for (var field : List.of(ChronoField.MONTH_OF_YEAR, ChronoField.DAY_OF_MONTH)) {
                if (!date.isSupported(field)) {
                    break;
                }
                numbers.add(date.get(field));
            }
            return numbers;
        }

        /**
         * Sets the title.
         *
         * @param title the title
         * @return this builder
         */
        public Builder title(String title) {
            return set("title", title);
        }

        /**
         * Sets the authors.
         *
         * @param names the persons and institutions
         * @return this builder
         */
        public Builder author(Name... names) {
            return names("author", names);
        }

        /**
         * Sets the date of publication.
         *
         * @param date a year, a month or a day
         * @return this builder
         */
        public Builder issued(TemporalAccessor date) {
            return date("issued", date);
        }

        /**
         * Makes the reference. The builder can be used again.
         *
         * @return the reference
         */
        public Reference build() {
            return new Reference(Collections.unmodifiableMap(new LinkedHashMap<>(variables)));
        }
    }
}

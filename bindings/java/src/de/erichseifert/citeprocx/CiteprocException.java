package de.erichseifert.citeprocx;

import java.util.OptionalLong;

/** Styles, locales or data that cannot be used. */
public final class CiteprocException extends RuntimeException implements RenderResult {
    private static final long serialVersionUID = 1;

    /** What is wrong with the input. */
    public enum Kind {
        /** It is not well-formed XML or JSON. */
        SYNTAX,
        /** It is well-formed, but wrong. */
        INVALID,
        /** It exceeds a {@link Limit}. */
        LIMIT
    }

    /** The kind of the error. */
    private final Kind kind;

    /** The byte of the input, or -1. */
    private final long offset;

    CiteprocException(String message, Kind kind, long offset) {
        super(offset < 0 ? message : message + " (byte " + offset + ")");
        this.kind = kind;
        this.offset = offset;
    }

    /**
     * Returns what is wrong with the input.
     *
     * @return the kind of the error
     */
    public Kind kind() {
        return kind;
    }

    /**
     * Returns the byte of the input at which the error is, if it is known.
     *
     * @return the offset, counted from zero
     */
    public OptionalLong offset() {
        return offset < 0 ? OptionalLong.empty() : OptionalLong.of(offset);
    }
}

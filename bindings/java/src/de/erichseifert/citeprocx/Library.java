package de.erichseifert.citeprocx;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.lang.foreign.AddressLayout;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** The functions of the C library and how to pass data to them. */
@SuppressWarnings("restricted")
final class Library {
    private static final AddressLayout POINTER = ValueLayout.ADDRESS;
    private static final ValueLayout.OfLong SIZE = ValueLayout.JAVA_LONG;
    private static final ValueLayout.OfInt INT = ValueLayout.JAVA_INT;

    /** The status for mistakes of the program. Those before it are for bad input. */
    private static final int ERROR_ARGUMENT = 4;

    // The letters stand for the types of the result and the arguments: p for a pointer, s for
    // size_t, i for a number with 32 bits, b for bool and v for void.

    static final Function CHANGES_CITATIONS = new Function("cpx_changes_citations", "ppp");
    static final Function CHANGES_CITATION_TEXTS = new Function("cpx_changes_citation_texts", "pp");
    static final Function CHANGES_ENTRIES = new Function("cpx_changes_entries", "ppp");
    static final Function CHANGES_ENTRY_TEXTS = new Function("cpx_changes_entry_texts", "pp");
    static final Function CHANGES_ORDER = new Function("cpx_changes_order", "bp");
    static final Function CHANGES_FREE = new Function("cpx_changes_free", "vp");
    static final Function CITATION_NEW = new Function("cpx_citation_new", "pi");
    static final Function CITATION_ADD = new Function("cpx_citation_add", "ippsp");
    static final Function CITATION_SET = new Function("cpx_citation_set", "ipipsp");
    static final Function CITATION_SET_AUTHORS = new Function("cpx_citation_set_authors", "ipip");
    static final Function CITATION_FREE = new Function("cpx_citation_free", "vp");
    static final Function DOCUMENT_NEW = new Function("cpx_document_new", "ippspsippp");
    static final Function DOCUMENT_SET_STYLE = new Function("cpx_document_set_style", "ipppspsp");
    static final Function DOCUMENT_ADD_REFERENCES =
            new Function("cpx_document_add_references", "ippp");
    static final Function DOCUMENT_SET_ABBREVIATIONS =
            new Function("cpx_document_set_abbreviations", "ippsp");
    static final Function DOCUMENT_SET_LANGUAGES =
            new Function("cpx_document_set_languages", "ippp");
    static final Function DOCUMENT_SET_LINKS = new Function("cpx_document_set_links", "ipbp");
    static final Function DOCUMENT_REMOVE_REFERENCE =
            new Function("cpx_document_remove_reference", "ippsp");
    static final Function DOCUMENT_SET_UNCITED = new Function("cpx_document_set_uncited", "ipppsp");
    static final Function DOCUMENT_CITATION_COUNT =
            new Function("cpx_document_citation_count", "sp");
    static final Function DOCUMENT_INSERT_CITATION =
            new Function("cpx_document_insert_citation", "ipspp");
    static final Function DOCUMENT_PUSH_CITATION =
            new Function("cpx_document_push_citation", "ippp");
    static final Function DOCUMENT_REPLACE_CITATION =
            new Function("cpx_document_replace_citation", "ipspp");
    static final Function DOCUMENT_REMOVE_CITATION =
            new Function("cpx_document_remove_citation", "ipsp");
    static final Function DOCUMENT_MOVE_CITATION =
            new Function("cpx_document_move_citation", "ipssp");
    static final Function DOCUMENT_SET_NOTE = new Function("cpx_document_set_note", "ipsip");
    static final Function DOCUMENT_UPDATE = new Function("cpx_document_update", "ippp");
    static final Function DOCUMENT_CITATION = new Function("cpx_document_citation", "ppsp");
    static final Function DOCUMENT_CITATIONS = new Function("cpx_document_citations", "ippp");
    static final Function DOCUMENT_BIBLIOGRAPHY =
            new Function("cpx_document_bibliography", "ipppp");
    static final Function DOCUMENT_LABELS = new Function("cpx_document_labels", "ippp");
    static final Function DOCUMENT_RENDER_CITATION =
            new Function("cpx_document_render_citation", "ipppp");
    static final Function DOCUMENT_RENDER_EACH =
            new Function("cpx_document_render_each", "ippppppp");
    static final Function DOCUMENT_FREE = new Function("cpx_document_free", "vp");
    static final Function LANGUAGES_NEW = new Function("cpx_languages_new", "p");
    static final Function LANGUAGES_ADD = new Function("cpx_languages_add", "ipipsp");
    static final Function LANGUAGES_SET_MAIN = new Function("cpx_languages_set_main", "ipiip");
    static final Function LANGUAGES_SHOW = new Function("cpx_languages_show", "ipiipspsp");
    static final Function LANGUAGES_FREE = new Function("cpx_languages_free", "vp");
    static final Function LIMITS_NEW = new Function("cpx_limits_new", "p");
    static final Function LIMITS_SET = new Function("cpx_limits_set", "ipisp");
    static final Function LIMITS_FREE = new Function("cpx_limits_free", "vp");
    static final Function LOCALE_PARSE = new Function("cpx_locale_parse", "ipsppp");
    static final Function LOCALE_LANG = new Function("cpx_locale_lang", "ppp");
    static final Function LOCALE_FREE = new Function("cpx_locale_free", "vp");
    static final Function REFERENCES_PARSE = new Function("cpx_references_parse", "ipsppp");
    static final Function REFERENCES_IDS = new Function("cpx_references_ids", "ippp");
    static final Function REFERENCES_FREE = new Function("cpx_references_free", "vp");
    static final Function RUNS_PARSE = new Function("cpx_runs_parse", "ipspp");
    static final Function RUNS_TEXTS = new Function("cpx_runs_texts", "pp");
    static final Function RUNS_LOOKS = new Function("cpx_runs_looks", "pp");
    static final Function RUNS_LINKS = new Function("cpx_runs_links", "pp");
    static final Function RUNS_FREE = new Function("cpx_runs_free", "vp");
    static final Function STYLE_PARSE = new Function("cpx_style_parse", "ipsppp");
    static final Function STYLE_COPY = new Function("cpx_style_copy", "pp");
    static final Function STYLE_ID = new Function("cpx_style_id", "ppp");
    static final Function STYLE_TITLE = new Function("cpx_style_title", "ppp");
    static final Function STYLE_PARENT = new Function("cpx_style_parent", "ppp");
    static final Function STYLE_DEFAULT_LOCALE = new Function("cpx_style_default_locale", "ppp");
    static final Function STYLE_USES_NOTES = new Function("cpx_style_uses_notes", "bp");
    static final Function STYLE_HAS_BIBLIOGRAPHY = new Function("cpx_style_has_bibliography", "bp");
    static final Function STYLE_HANGING_INDENT = new Function("cpx_style_hanging_indent", "bp");
    static final Function STYLE_ENTRY_SPACING = new Function("cpx_style_entry_spacing", "ip");
    static final Function STYLE_LINE_SPACING = new Function("cpx_style_line_spacing", "ip");
    static final Function STYLE_SECOND_FIELD_ALIGN =
            new Function("cpx_style_second_field_align", "ip");
    static final Function STYLE_WARNINGS = new Function("cpx_style_warnings", "ippp");
    static final Function STYLE_LOCALES = new Function("cpx_style_locales", "ippspp");
    static final Function STYLE_MODULES = new Function("cpx_style_modules", "ippsppp");
    static final Function STYLE_ADD_MODULE = new Function("cpx_style_add_module", "ippspspp");
    static final Function STYLE_FREE = new Function("cpx_style_free", "vp");

    private static final Function ERROR_STATUS = new Function("cpx_error_status", "ip");
    private static final Function ERROR_MESSAGE = new Function("cpx_error_message", "ppp");
    private static final Function ERROR_OFFSET = new Function("cpx_error_offset", "bpp");
    private static final Function ERROR_FREE = new Function("cpx_error_free", "vp");
    private static final Function TEXTS_COUNT = new Function("cpx_texts_count", "sp");
    private static final Function TEXTS_OFFSETS = new Function("cpx_texts_offsets", "pp");
    private static final Function TEXTS_DATA = new Function("cpx_texts_data", "ppp");
    private static final Function TEXTS_FREE = new Function("cpx_texts_free", "vp");

    private Library() {}

    private static MemoryLayout layout(char letter) {
        return switch (letter) {
            case 'p' -> POINTER;
            case 's' -> SIZE;
            case 'i' -> INT;
            case 'b' -> ValueLayout.JAVA_BOOLEAN;
            default -> throw new AssertionError(letter);
        };
    }

    /**
     * A function of the library. It is looked up when it is called for the first time, because this
     * takes several milliseconds and most programs need only a few of them.
     */
    static final class Function {
        private final String name;
        private final String types;
        private MethodHandle handle;

        private Function(String name, String types) {
            this.name = name;
            this.types = types;
        }

        /** Two threads can do this at once, which has no other effect than one doing it. */
        private MethodHandle handle() {
            MethodHandle known = handle;
            if (known == null) {
                known = bind(name, types);
                handle = known;
            }
            return known;
        }
    }

    /** The library is loaded with the first function. */
    private static final class Symbols {
        static final SymbolLookup ALL = load();
    }

    private static MethodHandle bind(String name, String types) {
        MemoryLayout[] arguments =
                types.chars().skip(1).mapToObj(c -> layout((char) c)).toArray(MemoryLayout[]::new);
        FunctionDescriptor descriptor =
                types.charAt(0) == 'v'
                        ? FunctionDescriptor.ofVoid(arguments)
                        : FunctionDescriptor.of(layout(types.charAt(0)), arguments);
        MemorySegment address =
                Symbols.ALL.find(name).orElseThrow(() -> new UnsatisfiedLinkError(name));
        return Linker.nativeLinker()
                .downcallHandle(address, descriptor)
                .asType(descriptor.toMethodType().generic())
                .asSpreader(Object[].class, arguments.length);
    }

    private static SymbolLookup load() {
        if (POINTER.byteSize() != 8) {
            throw new UnsatisfiedLinkError("citeprocx needs a Java with 64 bits");
        }
        try {
            String path = System.getProperty("citeprocx.library");
            SymbolLookup symbols =
                    path == null
                            ? unpack()
                            : SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            MethodHandle version =
                    Linker.nativeLinker()
                            .downcallHandle(
                                    symbols.find("cpx_abi_version").orElseThrow(),
                                    FunctionDescriptor.of(INT));
            if ((int) version.invokeExact() != 2) {
                throw new UnsatisfiedLinkError("the library does not belong to this version");
            }
            return symbols;
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new AssertionError(e);
        }
    }

    /** Loads the library in the archive, which has to be a file for that. */
    private static SymbolLookup unpack() throws IOException {
        String system = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String processor =
                switch (System.getProperty("os.arch")) {
                    case "amd64", "x86_64" -> "x86_64";
                    case "aarch64", "arm64" -> "aarch64";
                    case String other -> other;
                };
        String directory;
        String name;
        if (system.startsWith("windows")) {
            directory = "windows-" + processor;
            name = "citeprocx.dll";
        } else if (system.startsWith("mac")) {
            directory = "macos-" + processor;
            name = "libciteprocx.dylib";
        } else {
            directory = system + "-" + processor + (isMusl() ? "-musl" : "");
            name = "libciteprocx.so";
        }
        // Only this user can write to the new directory.
        Path parent = Files.createTempDirectory("citeprocx");
        Path file = parent.resolve(name);
        try (InputStream in =
                Library.class.getResourceAsStream("native/" + directory + "/" + name)) {
            if (in == null) {
                throw new UnsatisfiedLinkError(
                        "this package has no library for "
                                + directory
                                + "; build it and set the system property citeprocx.library");
            }
            Files.copy(in, file);
            return SymbolLookup.libraryLookup(file, Arena.global());
        } finally {
            // Windows does not delete a library that is in use, so it is left there.
            if (!system.startsWith("windows")) {
                Files.deleteIfExists(file);
                Files.delete(parent);
            }
        }
    }

    private static boolean isMusl() {
        try {
            return Files.readString(Path.of("/proc/self/maps"), StandardCharsets.ISO_8859_1)
                    .contains("ld-musl");
        } catch (IOException e) {
            return false;
        }
    }

    /** Calls a function. The values must have exactly the types that it was bound with. */
    static Object call(Function function, Object... values) {
        try {
            return function.handle().invokeExact(values);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new AssertionError(e);
        }
    }

    static MemorySegment pointer(Function function, Object... values) {
        return (MemorySegment) call(function, values);
    }

    static boolean test(Function function, Object... values) {
        return (boolean) call(function, values);
    }

    /** Memory for the arguments and results of some calls. */
    static final class Call implements AutoCloseable {
        private final Arena arena = Arena.ofConfined();
        private final MemorySegment error = arena.allocate(POINTER);

        @Override
        public void close() {
            arena.close();
        }

        /** Calls a function that can fail. Its last argument, the error, is added here. */
        void run(Function function, Object... values) {
            Object[] all = java.util.Arrays.copyOf(values, values.length + 1);
            all[values.length] = error;
            if ((int) call(function, all) != 0) {
                throw failure();
            }
        }

        private RuntimeException failure() {
            MemorySegment handle = error.get(POINTER, 0);
            int status = (int) call(ERROR_STATUS, handle);
            String message = text(ERROR_MESSAGE, handle);
            MemorySegment place = arena.allocate(SIZE);
            long offset = test(ERROR_OFFSET, handle, place) ? place.get(SIZE, 0) : -1;
            call(ERROR_FREE, handle);
            CiteprocException.Kind[] kinds = CiteprocException.Kind.values();
            if (status >= 1 && status <= kinds.length) {
                return new CiteprocException(message, kinds[status - 1], offset);
            }
            return status == ERROR_ARGUMENT
                    ? new IllegalArgumentException(message)
                    : new IllegalStateException(message);
        }

        /** Makes a place for a result. */
        MemorySegment place() {
            return arena.allocate(POINTER);
        }

        /** Calls a function whose last result is a new handle. */
        MemorySegment make(Function function, Object... values) {
            MemorySegment place = place();
            Object[] all = java.util.Arrays.copyOf(values, values.length + 1);
            all[values.length] = place;
            run(function, all);
            return at(place);
        }

        /** Calls a function whose last results are new lists of texts. */
        List<List<String>> lists(int count, Function function, Object... values) {
            Object[] all = java.util.Arrays.copyOf(values, values.length + count);
            for (int i = values.length; i < all.length; i++) {
                all[i] = place();
            }
            run(function, all);
            List<List<String>> lists = new ArrayList<>(count);
            for (int i = values.length; i < all.length; i++) {
                lists.add(take(at((MemorySegment) all[i])));
            }
            return lists;
        }

        MemorySegment pass(byte[] data) {
            return data.length == 0
                    ? MemorySegment.NULL
                    : arena.allocateFrom(ValueLayout.JAVA_BYTE, data);
        }

        MemorySegment passPointers(List<MemorySegment> pointers) {
            MemorySegment array = arena.allocate(POINTER, Math.max(1, pointers.size()));
            for (int i = 0; i < pointers.size(); i++) {
                array.setAtIndex(POINTER, i, pointers.get(i));
            }
            return array;
        }

        MemorySegment passSizes(long[] sizes) {
            return arena.allocateFrom(SIZE, sizes);
        }

        /** Copies a text that belongs to a handle, which is null if there is none. */
        String text(Function function, Object... values) {
            MemorySegment length = arena.allocate(SIZE);
            Object[] all = java.util.Arrays.copyOf(values, values.length + 1);
            all[values.length] = length;
            MemorySegment address = pointer(function, all);
            if (address.equals(MemorySegment.NULL)) {
                return null;
            }
            byte[] bytes = address.reinterpret(length.get(SIZE, 0)).toArray(ValueLayout.JAVA_BYTE);
            return new String(bytes, StandardCharsets.UTF_8);
        }

        /** Copies the changed positions. */
        long[] positions(Function function, MemorySegment changes) {
            MemorySegment count = arena.allocate(SIZE);
            MemorySegment address = pointer(function, changes, count);
            return address.reinterpret(count.get(SIZE, 0) * 8).toArray(SIZE);
        }
    }

    /** Reads a handle from its place. */
    static MemorySegment at(MemorySegment place) {
        return place.get(POINTER, 0);
    }

    static int[] numbers(MemorySegment address, int count) {
        return address.reinterpret(count * 4L).toArray(INT);
    }

    static byte[] utf8(String text) {
        return text.getBytes(StandardCharsets.UTF_8);
    }

    /** Copies all texts of a list that belongs to another handle. */
    static List<String> texts(MemorySegment list) {
        int count = Math.toIntExact((long) call(TEXTS_COUNT, list));
        long[] ends = pointer(TEXTS_OFFSETS, list).reinterpret((count + 1L) * 8).toArray(SIZE);
        byte[] all =
                pointer(TEXTS_DATA, list, MemorySegment.NULL)
                        .reinterpret(ends[count])
                        .toArray(ValueLayout.JAVA_BYTE);
        List<String> texts = new ArrayList<>(count);
        for (int i = 0; i < count; i++) {
            int start = (int) ends[i];
            texts.add(new String(all, start, (int) ends[i + 1] - start, StandardCharsets.UTF_8));
        }
        return java.util.Collections.unmodifiableList(texts);
    }

    /** Copies all texts of a new list and frees it. */
    static List<String> take(MemorySegment list) {
        try {
            return texts(list);
        } finally {
            call(TEXTS_FREE, list);
        }
    }

    /**
     * Returns a handle that is freed when nobody can reach it any more. A call that gets it as an
     * argument keeps it alive.
     */
    static MemorySegment owned(MemorySegment handle, Function free) {
        return handle.reinterpret(Arena.ofAuto(), address -> call(free, address));
    }
}

"""Plain data that goes into the library and comes out of it."""

from __future__ import annotations

import enum
from collections.abc import Iterable, Iterator, Sequence
from contextlib import contextmanager
from ctypes import byref, c_uint32, c_void_p
from dataclasses import dataclass, field, fields
from typing import Literal, NamedTuple, TypeAlias

from . import _library as lib

Format: TypeAlias = Literal[
    "html", "plain", "latex", "typst", "rtf", "markdown", "restructuredtext", "runs"
]
FORMATS: tuple[Format, ...] = (
    "html", "plain", "latex", "typst", "rtf", "markdown", "restructuredtext", "runs",
)  # fmt: skip

Authors: TypeAlias = Literal["shown", "hidden", "only"]
AUTHORS: tuple[Authors, ...] = ("shown", "hidden", "only")


@dataclass(frozen=True, slots=True)
class Cite:
    """A reference within a citation."""

    id: str
    #: The place in the source, for example a page.
    locator: str = ""
    #: The kind of locator, for example ``"chapter"``. Pages if it is empty.
    label: str = ""
    #: Texts around the cite. They may contain the same markup as a title.
    prefix: str = ""
    suffix: str = ""
    #: ``"hidden"`` leaves out the authors, as in "(1999)", and ``"only"`` shows
    #: nothing else. For "Doe (1999)", cite the reference with ``"only"`` and then
    #: with ``"hidden"``.
    authors: Authors = "shown"


@dataclass(frozen=True, slots=True)
class Citation:
    """One or more references that are cited at the same place."""

    cites: Sequence[Cite | str]
    #: The number of its footnote or endnote, or zero in the text.
    note: int = 0


#: What can be cited: the ``id`` of a reference is enough.
Citable: TypeAlias = Citation | Cite | str | Iterable[Cite | str]


class Entry(NamedTuple):
    """An entry of the bibliography."""

    id: str
    text: str
    #: What stands in the left margin, for example ``"[1] "``, without markup. It
    #: is empty if the style has no such part, and it is also in the text.
    label: str = ""


class Rendered(NamedTuple):
    """A reference as it looks without any others."""

    citation: str
    #: The entry of the bibliography, or empty if the style has none.
    entry: str
    #: The label of the entry.
    label: str


@dataclass(frozen=True, slots=True)
class Changes:
    """The new texts after an update, by their positions."""

    citations: dict[int, str]
    entries: dict[int, str]
    #: Whether entries of the bibliography were added, removed or moved.
    order: bool


@dataclass(frozen=True, slots=True, kw_only=True)
class Limits:
    """Upper bounds for untrusted input. ``None`` stands for the default.

    They are counted in bytes and items, not in time, so that the same input
    always gives the same result.
    """

    #: Size of a style or locale file.
    xml_bytes: int | None = None
    #: Number of elements in a style or locale file.
    xml_elements: int | None = None
    #: Nesting of elements in a style or locale file.
    xml_depth: int | None = None
    #: Nesting of macro calls in a style.
    macro_depth: int | None = None
    #: Size of the references in JSON.
    json_bytes: int | None = None
    #: Nesting of arrays and objects in the references.
    json_depth: int | None = None
    #: Number of references that are added at once.
    references: int | None = None
    #: Work for one cite or bibliography entry.
    render_steps: int | None = None
    #: Work for all cites and entries of one update, on average.
    average_render_steps: int | None = None
    #: Work to tell the ambiguous cites of a document apart.
    disambiguation_steps: int | None = None
    #: What each reference adds to the limit before.
    average_disambiguation_steps: int | None = None
    #: Size of one citation or bibliography entry, without markup.
    output_bytes: int | None = None
    #: Size of all texts that a document keeps.
    document_bytes: int | None = None


@contextmanager
def limits_handle(limits: Limits | None) -> Iterator[int | None]:
    if limits is None:
        yield None
        return
    handle = lib.limits_new()
    try:
        # The fields have the order of the constants in the C interface.
        for which, limit in enumerate(fields(limits)):
            value = getattr(limits, limit.name)
            if value is not None:
                if value < 0:
                    raise ValueError(f"{limit.name} must not be negative")
                lib.limits_set(handle, which, value)
        yield handle
    finally:
        lib.limits_free(handle)


Version: TypeAlias = Literal["original", "transliteration", "translation"]
_VERSIONS: tuple[Version, ...] = ("original", "transliteration", "translation")


@dataclass(frozen=True, slots=True, kw_only=True)
class Versions:
    """What is shown of a field that the data has in several languages."""

    #: The original takes its place if the data does not have it.
    main: Version = "original"
    #: Further versions behind the main one, each between two texts, such as
    #: ``(" [", "]")``.
    original: tuple[str, str] | None = None
    transliteration: tuple[str, str] | None = None
    translation: tuple[str, str] | None = None


@dataclass(frozen=True, slots=True, kw_only=True)
class Languages:
    """What a document shows of fields that the data has in several languages.

    The data has them in the ``multi`` objects of Jurism. The lists contain tags
    such as ``"ja-alalc97"`` or ``"en"``, the preferred one first.
    """

    transliterations: Sequence[str] = ()
    translations: Sequence[str] = ()
    #: The versions by which references are sorted instead of the original.
    sorting: Sequence[str] = ()
    persons: Versions = field(default_factory=Versions)
    institutions: Versions = field(default_factory=Versions)
    #: Titles of works, series and events, and genres and media.
    titles: Versions = field(default_factory=Versions)
    #: Titles of journals and other containers, and names of archives.
    journals: Versions = field(default_factory=Versions)
    publishers: Versions = field(default_factory=Versions)
    #: Places of publishers, events and archives, and jurisdictions.
    places: Versions = field(default_factory=Versions)


@contextmanager
def languages_handle(languages: Languages) -> Iterator[int]:
    handle = lib.languages_new()
    try:
        lists = (languages.transliterations, languages.translations, languages.sorting)
        for version, tags in enumerate(lists, start=1):
            for tag in tags:
                lib.languages_add(handle, version, *lib.encode(tag))
        groups = (
            languages.persons,
            languages.institutions,
            languages.titles,
            languages.journals,
            languages.publishers,
            languages.places,
        )
        for which, group in enumerate(groups):
            if group.main not in _VERSIONS:
                raise ValueError(f"main must be one of {', '.join(_VERSIONS)}")
            lib.languages_set_main(handle, which, _VERSIONS.index(group.main))
            shown = (group.original, group.transliteration, group.translation)
            for version, around in enumerate(shown):
                if around is not None:
                    prefix, suffix = around
                    lib.languages_show(
                        handle, which, version, *lib.encode(prefix), *lib.encode(suffix)
                    )
        yield handle
    finally:
        lib.languages_free(handle)


def new_citation(citation: Citable, note: int | None) -> int:
    """Makes a handle, which the caller has to free."""
    if isinstance(citation, Citation):
        note = citation.note if note is None else note
        citation = citation.cites
    cites = (citation,) if isinstance(citation, (Cite, str)) else citation
    note = note or 0
    if not 0 <= note < 1 << 32:
        raise ValueError(f"{note} is no number of a note")
    handle: int = lib.citation_new(note)
    try:
        for cite in cites:
            if isinstance(cite, str):
                data = cite.encode()
                lib.citation_add(handle, data, len(data))
                continue
            data = cite.id.encode()
            lib.citation_add(handle, data, len(data))
            for part, value in enumerate((cite.locator, cite.label, cite.prefix, cite.suffix)):
                if value:
                    data = value.encode()
                    lib.citation_set(handle, part, data, len(data))
            if cite.authors != "shown":
                if cite.authors not in AUTHORS:
                    raise ValueError(f"the authors must be one of {', '.join(AUTHORS)}")
                lib.citation_set_authors(handle, AUTHORS.index(cite.authors))
    except BaseException:
        lib.citation_free(handle)
        raise
    return handle


class Look(enum.Flag):
    """The look of a :class:`Run`."""

    NORMAL = 0
    ITALIC = 1 << 0
    OBLIQUE = 1 << 1
    BOLD = 1 << 2
    LIGHT = 1 << 3
    SMALL_CAPS = 1 << 4
    UNDERLINE = 1 << 5
    SUPERSCRIPT = 1 << 6
    SUBSCRIPT = 1 << 7
    #: The run is the first one in one of the parts below, or behind it.
    STARTS_PART = 1 << 8
    #: The run belongs to a paragraph of its own.
    PARAGRAPH = 1 << 9
    #: The run stands to the left of the entry, for example as its number.
    LEFT_MARGIN = 1 << 10
    #: The run stands to the right of the left margin.
    RIGHT_INLINE = 1 << 11
    #: The run belongs to an indented paragraph.
    INDENT = 1 << 12


class Run(NamedTuple):
    """A piece of text that looks the same everywhere."""

    text: str
    look: Look
    #: The target of the link to which the run belongs, or empty.
    link: str = ""


def parse_runs(text: str) -> list[Run]:
    """Takes a text of a document with the format ``"runs"`` apart."""
    handle = c_void_p()
    lib.runs_parse(*lib.encode(text), byref(handle))
    try:
        parts = lib.texts(lib.runs_texts(handle))
        looks = lib.numbers(lib.runs_looks(handle), len(parts), c_uint32)
        links = lib.texts(lib.runs_links(handle))
    finally:
        lib.runs_free(handle)
    return list(map(Run, parts, map(Look, looks), links))

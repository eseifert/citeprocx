"""Documents with citations and a bibliography."""

from __future__ import annotations

import operator
from collections.abc import Callable, Iterable, Iterator, Mapping, Sequence
from ctypes import byref, c_char_p, c_size_t, c_void_p
from threading import Lock
from types import TracebackType
from typing import Any, Self, SupportsIndex, TypeAlias, overload

from . import _library as lib
from ._style import Locale, References, Style, json_of
from ._types import (
    FORMATS,
    Changes,
    Citable,
    Entry,
    Format,
    Languages,
    Limits,
    Rendered,
    languages_handle,
    limits_handle,
    new_citation,
)

#: Those that :meth:`Style.locales` lists, or a function that finds them for a style
#: and a language, such as ``citeprocx_locales.for_style``.
Locales: TypeAlias = Iterable[Locale] | Callable[[Style, str | None], Iterable[Locale]]


class Document(Sequence[str]):
    """The citations and the bibliography of a document.

    It is a sequence with the texts of the citations, which can be edited. Edits
    are cheap and only collected. :meth:`update` renders them and tells which
    texts are new. Reading a text before that is an error.

    ``lang`` is its language, by default that of the style. If ``locales`` is a
    function, it is called with that. A list has to be made for the same language,
    or the terms come out in another one.

    With ``links``, the variables ``URL``, ``DOI``, ``PMID`` and ``PMCID`` become
    links.

    A document can be used by several threads, but only one at a time gets to
    work with it.
    """

    __slots__ = ("__weakref__", "_handle", "_is_current", "_lock")

    def __init__(
        self,
        style: Style,
        *,
        locales: Locales,
        lang: str | None = None,
        format: Format = "html",
        links: bool = False,
        limits: Limits | None = None,
    ) -> None:
        self._lock = Lock()
        self._handle: c_void_p | None = None
        self._is_current = True
        if format not in FORMATS:
            raise ValueError(f"the format must be one of {', '.join(FORMATS)}")
        given = _checked(style, locales, lang)
        handle = c_void_p()
        with limits_handle(limits) as raw_limits:
            lib.document_new(
                style._handle,
                *lib.encode(lang),
                *_pointers(given),
                FORMATS.index(format),
                raw_limits,
                byref(handle),
            )
        self._handle = handle
        if links:
            lib.document_set_links(handle, True)

    # The caller of these methods has the lock.

    def _open(self) -> c_void_p:
        if self._handle is None:
            raise ValueError("the document is closed")
        return self._handle

    def _current(self) -> c_void_p:
        if not self._is_current:
            raise RuntimeError("the document has edits, call update() to render them")
        return self._open()

    def _edit(self, function: lib.Function, *arguments: Any) -> None:
        function(self._open(), *arguments)
        self._is_current = False

    def close(self) -> None:
        """Frees the document. A ``with`` block does this at its end."""
        with self._lock:
            handle, self._handle = self._handle, None
            lib.document_free(handle)

    def __enter__(self) -> Self:
        return self

    def __exit__(
        self,
        kind: type[BaseException] | None,
        error: BaseException | None,
        trace: TracebackType | None,
    ) -> None:
        self.close()

    def __del__(self, free: lib.Function = lib.document_free) -> None:
        free(getattr(self, "_handle", None))

    # References and settings

    def set_style(self, style: Style, *, locales: Locales, lang: str | None = None) -> None:
        """Changes the style and the language, but keeps everything else."""
        given = _checked(style, locales, lang)
        settings = (style._handle, *lib.encode(lang), *_pointers(given))
        with self._lock:
            self._edit(lib.document_set_style, *settings)

    def add_references(self, references: References) -> None:
        """Adds references as mappings with the names of CSL-JSON, or as JSON.

        One with a known ``id`` replaces the old one. They only appear in the
        bibliography if they are cited or listed as uncited.
        """
        data = json_of(references)
        with self._lock:
            self._edit(lib.document_add_json, data, len(data))

    def remove_reference(self, id: str) -> None:
        """Removes a reference that is no longer cited."""
        with self._lock:
            self._edit(lib.document_remove_reference, *lib.encode(id))

    def set_uncited(self, ids: Iterable[str]) -> None:
        """Sets the references that stand in the bibliography without a citation."""
        uncited = _uncited(ids)
        with self._lock:
            self._edit(lib.document_set_uncited, *uncited)

    def set_abbreviations(self, lists: Mapping[str, Any] | str | bytes) -> None:
        """Sets short forms for titles, places, institutions and numbers.

        There is a list for each jurisdiction and one for all others:
        ``{"default": {"container-title": {"Journal of Biology": "J. Biol."}}}``
        """
        data = json_of(lists)
        with self._lock:
            self._edit(lib.document_set_abbreviations, data, len(data))

    def set_languages(self, languages: Languages) -> None:
        """Sets what is shown of fields that the data has in several languages."""
        with languages_handle(languages) as settings, self._lock:
            self._edit(lib.document_set_languages, settings)

    # Citations

    def _count(self) -> int:
        return int(lib.document_citation_count(self._open()))

    def _place(self, index: SupportsIndex) -> int:
        place = operator.index(index)
        count = self._count()
        if not -count <= place < count:
            raise IndexError(f"there is no citation {place}")
        return place % count

    def __len__(self) -> int:
        with self._lock:
            return self._count()

    @overload
    def __getitem__(self, index: SupportsIndex) -> str: ...
    @overload
    def __getitem__(self, index: slice) -> list[str]: ...
    def __getitem__(self, index: SupportsIndex | slice) -> str | list[str]:
        with self._lock:
            handle = self._current()
            if isinstance(index, slice):
                return lib.list_of(lib.document_citations, handle)[index]
            return lib.text(lib.document_citation, handle, self._place(index)) or ""

    def __iter__(self) -> Iterator[str]:
        return iter(self[:])

    def append(self, citation: Citable, *, note: int | None = None) -> None:
        """Adds a citation at the end.

        It can be a :class:`Citation`, a :class:`Cite`, the ``id`` of a
        reference, or a list of the last two.
        """
        new = new_citation(citation, note)
        try:
            with self._lock:
                self._edit(lib.document_push_citation, new)
        finally:
            lib.citation_free(new)

    def insert(self, index: SupportsIndex, citation: Citable, *, note: int | None = None) -> None:
        """Adds a citation in front of the one with this index."""
        new = new_citation(citation, note)
        try:
            with self._lock:
                # As in a list, a large index stands for the end.
                count = self._count()
                place = operator.index(index)
                place = max(place + count, 0) if place < 0 else min(place, count)
                self._edit(lib.document_insert_citation, place, new)
        finally:
            lib.citation_free(new)

    def __setitem__(self, index: SupportsIndex, citation: Citable) -> None:
        new = new_citation(citation, None)
        try:
            with self._lock:
                self._edit(lib.document_replace_citation, self._place(index), new)
        finally:
            lib.citation_free(new)

    def __delitem__(self, index: SupportsIndex) -> None:
        with self._lock:
            self._edit(lib.document_remove_citation, self._place(index))

    def move(self, index: SupportsIndex, to: SupportsIndex) -> None:
        """Moves a citation, so that it has the index ``to`` afterwards."""
        with self._lock:
            self._edit(lib.document_move_citation, self._place(index), self._place(to))

    def set_note(self, index: SupportsIndex, note: int) -> None:
        """Changes the number of the note in which a citation stands."""
        if not 0 <= note < 1 << 32:
            raise ValueError(f"{note} is no number of a note")
        with self._lock:
            self._edit(lib.document_set_note, self._place(index), note)

    # Texts

    def update(self) -> Changes:
        """Renders everything that has changed since the last update.

        If one citation or entry exceeds a limit, the error names it. The
        document can be used again after the cause is corrected.
        """
        raw = c_void_p()
        with self._lock:
            lib.document_update(self._open(), byref(raw))
            self._is_current = True
        try:
            return Changes(
                _pairs(lib.changes_citations, lib.changes_citation_texts, raw),
                _pairs(lib.changes_entries, lib.changes_entry_texts, raw),
                bool(lib.changes_order(raw)),
            )
        finally:
            lib.changes_free(raw)

    @property
    def bibliography(self) -> list[Entry]:
        """The entries, or none if the style has no bibliography."""
        with self._lock:
            return _entries(self._current())

    def render(self, citation: Citable, *, note: int | None = None) -> str:
        """Renders a citation without adding it, for example for a preview.

        The references must belong to the bibliography since the last update.
        """
        new = new_citation(citation, note)
        try:
            with self._lock:
                return lib.list_of(lib.document_render_citation, self._current(), new)[0]
        finally:
            lib.citation_free(new)

    def render_each(self, references: References) -> list[Rendered | lib.LimitError]:
        """Renders each reference as if it were the only one in a document.

        This is for lists whose items stand on their own, such as the results of
        a search. The document does not get the references, and those that it has
        make no difference.

        One that exceeds a limit has a :class:`LimitError` in its place, which is
        returned and not raised.
        """
        data = json_of(references)
        with self._lock:
            handle = self._open()
            lists = _lists(
                4, lambda *out: lib.document_render_each_json(handle, data, len(data), *out)
            )
        return [
            lib.LimitError(error) if error else Rendered(*texts)
            for *texts, error in zip(*lists, strict=True)
        ]


def render_bibliography(
    style: Style,
    references: References,
    *,
    locales: Locales,
    lang: str | None = None,
    format: Format = "html",
    links: bool = False,
    limits: Limits | None = None,
) -> list[Entry]:
    """Renders a bibliography with all of these references."""
    data = json_of(references)
    with Document(
        style, locales=locales, lang=lang, format=format, links=links, limits=limits
    ) as document:
        parsed = c_void_p()
        with limits_handle(limits) as raw_limits:
            lib.references_parse(data, len(data), raw_limits, byref(parsed))
        try:
            # Nobody else has the document, so there is no need for the lock.
            handle = document._open()
            lib.document_add_references(handle, parsed)
            lib.document_set_uncited(handle, *_uncited(lib.list_of(lib.references_ids, parsed)))
        finally:
            lib.references_free(parsed)
        lib.document_update(handle, None)
        return _entries(handle)


def _checked(style: Style, locales: Locales, lang: str | None) -> list[Locale]:
    given = list(locales(style, lang) if callable(locales) else locales)
    wanted = style.locales(lang)
    if not {locale.lang for locale in given}.intersection(wanted):
        raise lib.CiteprocError(
            f"none of the locales {', '.join(wanted)} was given; load their files, or install "
            "citeprocx[locales] and use locales=citeprocx_locales.for_style"
        )
    return given


def _pointers(locales: list[Locale]) -> tuple[Any, int]:
    # The array only has addresses. The caller keeps the locales alive.
    return (c_void_p * len(locales))(*(x._handle.value for x in locales)), len(locales)


def _pairs(positions: lib.Function, texts: lib.Function, changes: c_void_p) -> dict[int, str]:
    count = c_size_t()
    address = positions(changes, byref(count))
    return dict(zip(lib.numbers(address, count.value), lib.texts(texts(changes)), strict=True))


def _entries(handle: c_void_p) -> list[Entry]:
    ids, texts = _lists(2, lambda *out: lib.document_bibliography(handle, *out))
    return list(map(Entry, ids, texts, lib.list_of(lib.document_labels, handle)))


def _lists(count: int, call: Callable[..., None]) -> list[list[str]]:
    """Calls a function that makes several lists of texts."""
    lists = [c_void_p() for _ in range(count)]
    try:
        call(*map(byref, lists))
        return [lib.texts(texts) for texts in lists]
    finally:
        for texts in lists:
            lib.texts_free(texts)


def _uncited(ids: Iterable[str]) -> tuple[Any, Any, int]:
    encoded = [id.encode() for id in ids]
    count = len(encoded)
    return (c_char_p * count)(*encoded), (c_size_t * count)(*map(len, encoded)), count

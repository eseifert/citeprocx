"""Styles and locales."""

from __future__ import annotations

import json
from collections.abc import Iterable, Mapping
from ctypes import byref, c_void_p
from os import PathLike
from pathlib import Path
from typing import Any, Literal, TypeAlias

from . import _library as lib
from ._types import Limits, limits_handle

Data: TypeAlias = str | bytes | bytearray | memoryview

#: References as mappings with the names of CSL-JSON, or as CSL-JSON itself.
References: TypeAlias = Mapping[str, Any] | Iterable[Mapping[str, Any]] | Data


def json_of(value: object) -> bytes:
    """Writes mappings and other iterables as JSON."""

    def convert(other: object) -> object:
        if isinstance(other, Mapping):
            return dict(other)
        if isinstance(other, Iterable):
            return list(other)
        raise TypeError(f"{type(other).__name__} is no part of CSL-JSON")

    if isinstance(value, Data):
        return lib.content(value)
    return json.dumps(value, ensure_ascii=False, default=convert, separators=(",", ":")).encode()


class Locale:
    """The terms, dates and punctuation of a language.

    It never changes, so any number of threads can use one.
    """

    __slots__ = ("__weakref__", "_handle")
    _handle: c_void_p

    def __init__(self) -> None:
        raise TypeError("use Locale.parse or Locale.from_path")

    @classmethod
    def parse(cls, xml: Data, limits: Limits | None = None) -> Locale:
        """Reads a locale file, such as ``locales-en-US.xml``."""
        data = lib.content(xml)
        handle = c_void_p()
        with limits_handle(limits) as raw_limits:
            lib.locale_parse(data, len(data), raw_limits, byref(handle))
        self = object.__new__(cls)
        self._handle = handle
        return self

    @classmethod
    def from_path(cls, path: str | PathLike[str], limits: Limits | None = None) -> Locale:
        return cls.parse(Path(path).read_bytes(), limits)

    @property
    def lang(self) -> str | None:
        """The language, such as ``"de-AT"``."""
        return lib.text(lib.locale_lang, self._handle)

    def __repr__(self) -> str:
        return f"<Locale {self.lang}>"

    def __del__(self, free: lib.Function = lib.locale_free) -> None:
        free(getattr(self, "_handle", None))


class Style:
    """A compiled style.

    It never changes, so any number of threads and documents can use one.
    """

    __slots__ = ("__weakref__", "_handle")
    _handle: c_void_p

    def __init__(self) -> None:
        raise TypeError("use Style.parse or Style.from_path")

    @classmethod
    def _from_handle(cls, handle: Any) -> Style:
        self = object.__new__(cls)
        self._handle = handle
        return self

    @classmethod
    def parse(cls, xml: Data, limits: Limits | None = None) -> Style:
        """Reads and compiles a style file.

        Many styles for single journals only name another style. For them,
        ``parent`` is the address of the one to load instead.
        """
        data = lib.content(xml)
        handle = c_void_p()
        with limits_handle(limits) as raw_limits:
            lib.style_parse(data, len(data), raw_limits, byref(handle))
        return cls._from_handle(handle)

    @classmethod
    def from_path(cls, path: str | PathLike[str], limits: Limits | None = None) -> Style:
        return cls.parse(Path(path).read_bytes(), limits)

    @property
    def id(self) -> str:
        """The identifier, usually an address."""
        return lib.text(lib.style_id, self._handle) or ""

    @property
    def title(self) -> str:
        """The name for a list of styles."""
        return lib.text(lib.style_title, self._handle) or ""

    @property
    def parent(self) -> str | None:
        """The identifier of the style to use instead of this one."""
        return lib.text(lib.style_parent, self._handle)

    @property
    def default_locale(self) -> str | None:
        """The language that the style is meant for.

        If a style only names its parent, pass this language to the document.
        """
        return lib.text(lib.style_default_locale, self._handle)

    @property
    def uses_notes(self) -> bool:
        """Whether citations belong into footnotes or endnotes."""
        return bool(lib.style_uses_notes(self._handle))

    @property
    def has_bibliography(self) -> bool:
        return bool(lib.style_has_bibliography(self._handle))

    @property
    def hanging_indent(self) -> bool:
        """Whether all lines of a bibliography entry but the first are indented.

        The application lays out the entries, so it has to do this, and also what
        the next three properties tell.
        """
        return bool(lib.style_hanging_indent(self._handle))

    @property
    def entry_spacing(self) -> int:
        """The space between two entries, as a multiple of the height of a line."""
        return int(lib.style_entry_spacing(self._handle))

    @property
    def line_spacing(self) -> int:
        """The distance of the lines, as a multiple of the height of a line."""
        return int(lib.style_line_spacing(self._handle))

    @property
    def second_field_align(self) -> Literal["flush", "margin"] | None:
        """Where the first field of an entry stands, such as its number.

        With ``"flush"``, it starts at the margin of the text, and the rest is
        aligned next to it. With ``"margin"``, it stands in the margin.
        """
        choices: tuple[Literal["flush", "margin"] | None, ...] = (None, "flush", "margin")
        return choices[lib.style_second_field_align(self._handle)]

    @property
    def warnings(self) -> list[str]:
        """Problems that do not keep the style from working."""
        return lib.list_of(lib.style_warnings, self._handle)

    def locales(self, lang: str | None = None) -> list[str]:
        """The languages of the locale files that a document needs.

        The most important one comes first. If a file is missing, its terms come
        from the next one. The codes are safe to use in file names. ``lang`` is
        the language of the document, by default that of the style.
        """
        return lib.list_of(lib.style_locales, self._handle, *lib.encode(lang))

    def modules(self, references: References, lang: str | None = None) -> list[str]:
        """CSL-M: names of modules that could hold rules for these references.

        Load those that exist, add them with :meth:`with_modules`, and ask
        again, because a module can refer to another one.
        """
        data = json_of(references)
        handle = c_void_p()
        lib.references_parse(data, len(data), None, byref(handle))
        try:
            return lib.list_of(lib.style_modules, self._handle, *lib.encode(lang), handle)
        finally:
            lib.references_free(handle)

    def with_modules(self, modules: Mapping[str, Data], limits: Limits | None = None) -> Style:
        """CSL-M: returns a style that also has these modules."""
        style = Style._from_handle(c_void_p(lib.style_copy(self._handle)))
        with limits_handle(limits) as raw_limits:
            for name, xml in modules.items():
                data = lib.content(xml)
                lib.style_add_module(style._handle, *lib.encode(name), data, len(data), raw_limits)
        return style

    def __repr__(self) -> str:
        return f"<Style {self.id}>"

    def __del__(self, free: lib.Function = lib.style_free) -> None:
        free(getattr(self, "_handle", None))

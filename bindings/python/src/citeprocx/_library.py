"""The functions of the C library, and what all of them need."""

from __future__ import annotations

import ctypes
import sys
from collections.abc import Callable
from ctypes import POINTER, byref, c_bool, c_char_p, c_int32, c_size_t, c_uint32, c_void_p
from itertools import pairwise
from pathlib import Path
from typing import Any, Literal, NoReturn, TypeAlias

Kind: TypeAlias = Literal["syntax", "invalid", "limit"]


class CiteprocError(ValueError):
    """Styles, locales or data that cannot be used.

    ``kind`` is ``"syntax"`` if the input is not well-formed, ``"limit"`` for a
    :class:`LimitError`, and otherwise ``"invalid"``. ``offset`` is the byte of
    the input at which the error is, if it is known.
    """

    kind: Kind
    offset: int | None

    def __init__(self, message: str, kind: Kind = "invalid", offset: int | None = None) -> None:
        super().__init__(message, kind, offset)
        self.kind = kind
        self.offset = offset

    def __str__(self) -> str:
        message = str(self.args[0])
        return message if self.offset is None else f"{message} (byte {self.offset})"


class LimitError(CiteprocError):
    """Input that exceeds one of the :class:`Limits`."""

    def __init__(self, message: str, kind: Kind = "limit", offset: int | None = None) -> None:
        super().__init__(message, kind, offset)


_ABI_VERSION = 2
_NAMES = {"darwin": "libciteprocx.dylib", "win32": "citeprocx.dll"}
_PATH = str(Path(__file__).with_name(_NAMES.get(sys.platform, "libciteprocx.so")))

# Other threads can run during the calls of the first one. With the second one
# they wait, which is faster for functions that only take a moment.
_slow = ctypes.CDLL(_PATH)
_fast = ctypes.PyDLL(_PATH)

_OUT = POINTER(c_void_p)
_LENGTH = POINTER(c_size_t)
_TEXT = (c_char_p, c_size_t)

Function: TypeAlias = Callable[..., Any]


def _declare(library: ctypes.CDLL, name: str, result: Any, *arguments: Any) -> Function:
    function = library[f"cpx_{name}"]
    function.restype = result
    function.argtypes = arguments
    return function


def _raise(error: c_void_p, status: int) -> NoReturn:
    length = c_size_t()
    offset = c_size_t()
    try:
        address = _error_message(error, byref(length))
        message = ctypes.string_at(address, length.value).decode() if address else "unknown error"
        has_offset = _error_offset(error, byref(offset))
    finally:
        _error_free(error)
    if status in _KINDS:
        error_type = LimitError if _KINDS[status] == "limit" else CiteprocError
        raise error_type(message, _KINDS[status], offset.value if has_offset else None)
    if status == 4:
        raise ValueError(message)
    raise RuntimeError(message)


_KINDS: dict[int, Kind] = {1: "syntax", 2: "invalid", 3: "limit"}


def _fallible(library: ctypes.CDLL, name: str, *arguments: Any) -> Function:
    """A function that returns a status and has an error as its last argument."""
    function = _declare(library, name, c_int32, *arguments, _OUT)

    def call(*values: Any, new: Any = c_void_p, by: Any = byref) -> None:
        error = new()
        status = function(*values, by(error))
        if status:
            _raise(error, status)

    return call


_abi_version = _declare(_fast, "abi_version", c_uint32)
if _abi_version() != _ABI_VERSION:
    raise ImportError(f"{_PATH} does not belong to this version of citeprocx")

_error_message = _declare(_fast, "error_message", c_void_p, c_void_p, _LENGTH)
_error_offset = _declare(_fast, "error_offset", c_bool, c_void_p, _LENGTH)
_error_free = _declare(_fast, "error_free", None, c_void_p)

texts_count = _declare(_fast, "texts_count", c_size_t, c_void_p)
texts_data = _declare(_fast, "texts_data", c_void_p, c_void_p, _LENGTH)
texts_offsets = _declare(_fast, "texts_offsets", c_void_p, c_void_p)
texts_free = _declare(_fast, "texts_free", None, c_void_p)

limits_new = _declare(_fast, "limits_new", c_void_p)
limits_set = _fallible(_fast, "limits_set", c_void_p, c_int32, c_size_t)
limits_free = _declare(_fast, "limits_free", None, c_void_p)

style_parse = _fallible(_slow, "style_parse", *_TEXT, c_void_p, _OUT)
style_id = _declare(_fast, "style_id", c_void_p, c_void_p, _LENGTH)
style_title = _declare(_fast, "style_title", c_void_p, c_void_p, _LENGTH)
style_parent = _declare(_fast, "style_parent", c_void_p, c_void_p, _LENGTH)
style_default_locale = _declare(_fast, "style_default_locale", c_void_p, c_void_p, _LENGTH)
style_uses_notes = _declare(_fast, "style_uses_notes", c_bool, c_void_p)
style_has_bibliography = _declare(_fast, "style_has_bibliography", c_bool, c_void_p)
style_hanging_indent = _declare(_fast, "style_hanging_indent", c_bool, c_void_p)
style_entry_spacing = _declare(_fast, "style_entry_spacing", c_uint32, c_void_p)
style_line_spacing = _declare(_fast, "style_line_spacing", c_uint32, c_void_p)
style_second_field_align = _declare(_fast, "style_second_field_align", c_int32, c_void_p)
style_locales = _fallible(_fast, "style_locales", c_void_p, *_TEXT, _OUT)
style_warnings = _fallible(_fast, "style_warnings", c_void_p, _OUT)
style_modules = _fallible(_slow, "style_modules", c_void_p, *_TEXT, c_void_p, _OUT)
style_add_module = _fallible(_slow, "style_add_module", c_void_p, *_TEXT, *_TEXT, c_void_p)
style_copy = _declare(_fast, "style_copy", c_void_p, c_void_p)
style_free = _declare(_fast, "style_free", None, c_void_p)

locale_parse = _fallible(_slow, "locale_parse", *_TEXT, c_void_p, _OUT)
locale_lang = _declare(_fast, "locale_lang", c_void_p, c_void_p, _LENGTH)
locale_free = _declare(_fast, "locale_free", None, c_void_p)

references_parse = _fallible(_slow, "references_parse", *_TEXT, c_void_p, _OUT)
references_ids = _fallible(_fast, "references_ids", c_void_p, _OUT)
references_free = _declare(_slow, "references_free", None, c_void_p)

citation_new = _declare(_fast, "citation_new", c_void_p, c_uint32)
citation_add = _fallible(_fast, "citation_add", c_void_p, *_TEXT)
citation_set = _fallible(_fast, "citation_set", c_void_p, c_int32, *_TEXT)
citation_set_authors = _fallible(_fast, "citation_set_authors", c_void_p, c_int32)
citation_free = _declare(_fast, "citation_free", None, c_void_p)

languages_new = _declare(_fast, "languages_new", c_void_p)
languages_add = _fallible(_fast, "languages_add", c_void_p, c_int32, *_TEXT)
languages_set_main = _fallible(_fast, "languages_set_main", c_void_p, c_int32, c_int32)
languages_show = _fallible(_fast, "languages_show", c_void_p, c_int32, c_int32, *_TEXT, *_TEXT)
languages_free = _declare(_fast, "languages_free", None, c_void_p)

_LOCALES = (POINTER(c_void_p), c_size_t)
document_new = _fallible(
    _slow, "document_new", c_void_p, *_TEXT, *_LOCALES, c_int32, c_void_p, _OUT
)
document_set_style = _fallible(_slow, "document_set_style", c_void_p, c_void_p, *_TEXT, *_LOCALES)
document_add_json = _fallible(_slow, "document_add_json", c_void_p, *_TEXT)
document_add_references = _fallible(_slow, "document_add_references", c_void_p, c_void_p)
document_set_abbreviations = _fallible(_slow, "document_set_abbreviations", c_void_p, *_TEXT)
document_set_links = _fallible(_fast, "document_set_links", c_void_p, c_bool)
document_set_languages = _fallible(_fast, "document_set_languages", c_void_p, c_void_p)
document_remove_reference = _fallible(_slow, "document_remove_reference", c_void_p, *_TEXT)
document_set_uncited = _fallible(
    _slow, "document_set_uncited", c_void_p, POINTER(c_char_p), _LENGTH, c_size_t
)
document_citation_count = _declare(_fast, "document_citation_count", c_size_t, c_void_p)
document_push_citation = _fallible(_fast, "document_push_citation", c_void_p, c_void_p)
document_insert_citation = _fallible(
    _fast, "document_insert_citation", c_void_p, c_size_t, c_void_p
)
document_replace_citation = _fallible(
    _fast, "document_replace_citation", c_void_p, c_size_t, c_void_p
)
document_remove_citation = _fallible(_fast, "document_remove_citation", c_void_p, c_size_t)
document_move_citation = _fallible(_fast, "document_move_citation", c_void_p, c_size_t, c_size_t)
document_set_note = _fallible(_fast, "document_set_note", c_void_p, c_size_t, c_uint32)
document_update = _fallible(_slow, "document_update", c_void_p, _OUT)
document_citation = _declare(_fast, "document_citation", c_void_p, c_void_p, c_size_t, _LENGTH)
document_citations = _fallible(_slow, "document_citations", c_void_p, _OUT)
document_bibliography = _fallible(_slow, "document_bibliography", c_void_p, _OUT, _OUT)
document_labels = _fallible(_slow, "document_labels", c_void_p, _OUT)
document_render_citation = _fallible(_slow, "document_render_citation", c_void_p, c_void_p, _OUT)
document_render_each_json = _fallible(
    _slow, "document_render_each_json", c_void_p, *_TEXT, _OUT, _OUT, _OUT, _OUT
)
document_free = _declare(_slow, "document_free", None, c_void_p)

changes_citations = _declare(_fast, "changes_citations", c_void_p, c_void_p, _LENGTH)
changes_citation_texts = _declare(_fast, "changes_citation_texts", c_void_p, c_void_p)
changes_entries = _declare(_fast, "changes_entries", c_void_p, c_void_p, _LENGTH)
changes_entry_texts = _declare(_fast, "changes_entry_texts", c_void_p, c_void_p)
changes_order = _declare(_fast, "changes_order", c_bool, c_void_p)
changes_free = _declare(_fast, "changes_free", None, c_void_p)

runs_parse = _fallible(_slow, "runs_parse", *_TEXT, _OUT)
runs_texts = _declare(_fast, "runs_texts", c_void_p, c_void_p)
runs_looks = _declare(_fast, "runs_looks", c_void_p, c_void_p)
runs_links = _declare(_fast, "runs_links", c_void_p, c_void_p)
runs_free = _declare(_fast, "runs_free", None, c_void_p)


def text(function: Function, *arguments: Any) -> str | None:
    """Copies a text that belongs to a handle."""
    length = c_size_t()
    address = function(*arguments, byref(length))
    return ctypes.string_at(address, length.value).decode() if address else None


def numbers(address: int | None, count: int, kind: Any = c_size_t) -> list[int]:
    """Copies an array that belongs to a handle."""
    return list((kind * count).from_address(address)) if address and count else []


def texts(handle: Any) -> list[str]:
    """Copies all texts of a list at once."""
    length = c_size_t()
    address = texts_data(handle, byref(length))
    data = ctypes.string_at(address, length.value) if address else b""
    ends = numbers(texts_offsets(handle), texts_count(handle) + 1)
    if data.isascii():
        # Bytes and characters have the same places.
        whole = data.decode("ascii")
        return [whole[start:end] for start, end in pairwise(ends)]
    return [data[start:end].decode() for start, end in pairwise(ends)]


def list_of(function: Function, *arguments: Any) -> list[str]:
    """Calls a function that makes a list of texts."""
    handle = c_void_p()
    function(*arguments, byref(handle))
    try:
        return texts(handle)
    finally:
        texts_free(handle)


def encode(value: str | None) -> tuple[bytes | None, int]:
    """The two arguments for a text, for which ``None`` is null."""
    if value is None:
        return None, 0
    data = value.encode()
    return data, len(data)


def content(value: str | bytes | bytearray | memoryview) -> bytes:
    return value.encode() if isinstance(value, str) else bytes(value)

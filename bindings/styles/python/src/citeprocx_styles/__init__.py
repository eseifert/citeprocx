"""The styles of the Citation Style Language (CSL).

The files come from https://github.com/citation-style-language/styles and are
licensed under CC BY-SA 3.0.
"""

from __future__ import annotations

import zlib
from functools import lru_cache
from importlib.resources import files
from typing import NamedTuple

__all__ = ["Info", "available", "find", "read"]
# The date of the release. The script that builds the package sets it.
__version__ = "0.0.0"

_DATA = files(__name__) / "data"


class Info(NamedTuple):
    """What is known about a style without reading it."""

    name: str
    """The current name, such as ``"nature-genetics"``."""
    title: str
    lang: str | None
    """The language of the style, for the argument ``lang`` of a document."""
    parent: str | None
    """The name of the style that this one uses under its own title, if any."""
    citation_format: str
    """``"author-date"``, ``"numeric"``, ``"note"``, ``"author"`` or ``"label"``."""
    fields: tuple[str, ...]
    """The scientific fields in the terms of CSL. Many styles name none."""


class _Index(NamedTuple):
    dictionary: bytes
    # The other columns of the styles, or the new name.
    rows: dict[str, str]


@lru_cache(maxsize=1)
def _index() -> _Index:
    text = zlib.decompress((_DATA / "index.bin").read_bytes()).decode()
    header, *lines = text.split("\n")
    dictionary = zlib.decompress(_part(0, int(header.split("\t")[1])))
    rows = (line.split("\t", 1) for line in lines)
    return _Index(dictionary, {name: row for name, row in rows})


def _part(offset: int, length: int) -> bytes:
    with (_DATA / "styles.bin").open("rb") as file:
        file.seek(offset)
        return file.read(length)


def _find(name: str) -> tuple[Info, str]:
    rows = _index().rows
    row = rows[name]
    if "\t" not in row:
        name, row = row, rows[row]
    title, lang, citation_format, fields, place = row.split("\t")
    parent = None if " " in place else place
    return Info(name, title, lang or None, parent, citation_format, tuple(fields.split())), place


@lru_cache(maxsize=1)
def available() -> tuple[str, ...]:
    """The names of all styles, such as ``"apa"``, sorted and without former ones."""
    return tuple(sorted(name for name, row in _index().rows.items() if "\t" in row))


def find(name: str) -> Info:
    """The style with this name, which can be a former one.

    Raises ``KeyError`` if there is none.
    """
    return _find(name)[0]


def read(name: str) -> bytes:
    """The XML of a style, or of its parent if it has one.

    Raises ``KeyError`` if there is none with this name.
    """
    info, place = _find(name)
    if info.parent:
        place = _find(info.parent)[1]
    offset, length = map(int, place.split())
    data = _part(offset, length)
    return zlib.decompressobj(zdict=_index().dictionary).decompress(data)

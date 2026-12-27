"""The locales of the Citation Style Language (CSL) for citeprocx.

The files come from https://github.com/citation-style-language/locales and are
licensed under CC BY-SA 3.0.
"""

from __future__ import annotations

from functools import cache
from importlib.resources import files
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from citeprocx import Locale, Style

__all__ = ["available", "for_style", "read"]
__version__ = "0.6.0"

_DATA = files(__name__) / "data"


@cache
def available() -> tuple[str, ...]:
    """The languages for which there is a file, such as ``"en-US"``, sorted."""
    names = (path.name for path in _DATA.iterdir())
    return tuple(sorted(name[8:-4] for name in names if name.startswith("locales-")))


def read(lang: str) -> bytes:
    """The XML for one of the available languages."""
    if lang not in available():
        raise KeyError(lang)
    return (_DATA / f"locales-{lang}.xml").read_bytes()


# All of them together take less than 1 MB.
@cache
def _parsed(lang: str) -> Locale:
    from citeprocx import Locale

    return Locale.parse(read(lang))


def for_style(style: Style, lang: str | None = None) -> list[Locale]:
    """The locales that a document with this style needs.

    ``lang`` is the language of the document, by default that of the style.
    """
    return [_parsed(name) for name in style.locales(lang) if name in available()]

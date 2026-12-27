"""A processor for the Citation Style Language (CSL).

It turns references and a citation style into citations and bibliographies.
Styles, locales and references can be untrusted: broken input raises a
:class:`CiteprocError`, and :class:`Limits` bound the size of the input and the
work that it causes.
"""

from . import csl_json
from ._document import Document, Locales, render_bibliography
from ._library import CiteprocError, LimitError
from ._style import Locale, Style
from ._types import (
    Authors,
    Changes,
    Citation,
    Cite,
    Entry,
    Format,
    Languages,
    Limits,
    Look,
    Rendered,
    Run,
    Versions,
    parse_runs,
)

__all__ = [
    "Authors",
    "Changes",
    "Citation",
    "Cite",
    "CiteprocError",
    "Document",
    "Entry",
    "Format",
    "Languages",
    "LimitError",
    "Limits",
    "Locale",
    "Locales",
    "Look",
    "Rendered",
    "Run",
    "Style",
    "Versions",
    "csl_json",
    "parse_runs",
    "render_bibliography",
]
__version__ = "0.5.0"

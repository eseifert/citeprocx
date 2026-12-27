"""Styles, locales and errors."""

import copy
import subprocess
import sys
from pathlib import Path

import pytest

import citeprocx
from citeprocx import CiteprocError, LimitError, Limits, Locale, Look, Style

FILES = Path(__file__).parents[2] / "cases" / "files"


@pytest.fixture(scope="module")
def style() -> Style:
    return Style.from_path(FILES / "author-date.csl")


def test_style(style: Style) -> None:
    assert style.id == "http://example.org/styles/author-date"
    assert style.title == "Author and date"
    assert style.parent is None and style.default_locale == "en-US"
    assert style.has_bibliography and not style.uses_notes
    assert style.warnings == []
    assert style.locales() == ["en-US"]
    assert style.locales("de-AT") == ["de-AT", "de-DE", "en-US"]
    assert "author-date" in repr(style)
    dependent = Style.from_path(FILES / "dependent.csl")
    assert dependent.parent == style.id and dependent.default_locale == "de-DE"
    assert dependent.warnings == []
    with pytest.raises(ValueError, match="only names its parent"):
        dependent.locales()


def test_layout_of_the_bibliography(style: Style) -> None:
    def layout(style: Style) -> tuple[bool, int, int, str | None]:
        spacing = (style.entry_spacing, style.line_spacing)
        return (style.hanging_indent, *spacing, style.second_field_align)

    assert layout(style) == (True, 1, 1, None)
    xml = (FILES / "numeric.csl").read_text(encoding="utf-8")
    assert layout(Style.parse(xml)) == (False, 1, 1, "flush")
    xml = xml.replace('"flush"', '"margin" entry-spacing="0" line-spacing="2"')
    assert layout(Style.parse(xml)) == (False, 0, 2, "margin")


def test_input_types() -> None:
    xml = (FILES / "notes.csl").read_bytes()
    for data in (xml, xml.decode(), bytearray(xml), memoryview(xml)):
        assert Style.parse(data).title == "Notes"
    with pytest.raises(TypeError):
        Style()
    with pytest.raises(TypeError):
        Locale()


def test_errors() -> None:
    with pytest.raises(CiteprocError) as caught:
        Style.parse("<style")
    assert caught.value.kind == "syntax" and caught.value.offset is not None
    assert str(caught.value).endswith(f"(byte {caught.value.offset})")
    assert copy.copy(caught.value).kind == "syntax"
    assert not isinstance(caught.value, LimitError)
    with pytest.raises(LimitError) as over:
        Style.from_path(FILES / "notes.csl", Limits(xml_bytes=10))
    again = copy.copy(over.value)
    assert isinstance(again, LimitError) and again.kind == "limit"
    assert str(again) == str(over.value)
    with pytest.raises(ValueError, match="negative"):
        Style.parse("", Limits(xml_bytes=-1))
    with pytest.raises(FileNotFoundError):
        Locale.from_path(FILES / "missing.xml")


def test_runs() -> None:
    runs = citeprocx.parse_runs("a\x1bib\x1bbc\x1b/\x1b/")
    looks = [(run.text, run.look) for run in runs]
    assert looks == [("a", Look.NORMAL), ("b", Look.ITALIC), ("c", Look.ITALIC | Look.BOLD)]
    assert runs[0] == ("a", Look.NORMAL, "")


@pytest.mark.skipif(
    not hasattr(sys, "_is_gil_enabled"), reason="this version always has the global lock"
)
def test_global_lock_stays_off() -> None:
    code = "import sys, citeprocx; print(sys._is_gil_enabled())"
    before = sys._is_gil_enabled()  # type: ignore[attr-defined,unused-ignore]
    output = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True)
    assert output.stdout.strip() == str(before)

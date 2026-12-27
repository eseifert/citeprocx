"""What is special about this package. The texts are tested by the cases."""

import gc
import json
import sys
import threading
from collections.abc import Iterator
from pathlib import Path
from types import MappingProxyType

import pytest

import citeprocx
from citeprocx import (
    Citation,
    Cite,
    CiteprocError,
    Document,
    LimitError,
    Limits,
    Locale,
    Rendered,
    Style,
)

FILES = Path(__file__).parents[2] / "cases" / "files"
REFERENCES = json.loads((FILES / "references.json").read_bytes())


@pytest.fixture(scope="module")
def style() -> Style:
    return Style.from_path(FILES / "author-date.csl")


@pytest.fixture(scope="module")
def locales() -> list[Locale]:
    return [Locale.from_path(str(FILES / "locales-en-US.xml"))]


@pytest.fixture
def document(style: Style, locales: list[Locale]) -> Iterator[Document]:
    with Document(style, locales=locales, format="plain") as document:
        document.add_references(REFERENCES)
        yield document


def test_locales_are_parsed_once(style: Style) -> None:
    package = pytest.importorskip("citeprocx_locales")
    first = [package.for_style(style, lang) for lang in package.available()]
    again = [package.for_style(style, lang) for lang in package.available()]
    assert all(a is b for x, y in zip(first, again, strict=True) for a, b in zip(x, y, strict=True))


def test_locales_for_the_language_of_the_document(style: Style, locales: list[Locale]) -> None:
    xml = (FILES / "locales-en-US.xml").read_text("utf-8")
    german = Locale.parse(xml.replace("en-US", "de-DE").replace(">and<", ">und<"))
    calls = []

    def find(style: Style, lang: str | None) -> list[Locale]:
        calls.append(lang)
        return [german] if lang == "de-DE" else locales

    names = [{"family": "Doe"}, {"family": "Roe"}]
    data = [{"id": "a", "type": "book", "title": "A", "author": names}]
    (entry,) = citeprocx.render_bibliography(style, data, locales=find, lang="de-DE")
    assert "und Roe" in entry.text
    with Document(style, locales=find, lang="de-DE") as document:
        document.set_style(style, locales=find)
        assert "and Roe" in getattr(document.render_each(data)[0], "text", "")
    assert calls == ["de-DE", "de-DE", None]


def test_wrong_arguments(style: Style, locales: list[Locale]) -> None:
    with pytest.raises(ValueError, match="html, plain"):
        Document(style, locales=locales, format="word")  # type: ignore[arg-type]
    with pytest.raises(CiteprocError, match=r"en-US.*citeprocx\[locales\]"):
        Document(style, locales=[])


def test_sequence(document: Document) -> None:
    document.append("doe")
    document.append(["mueller", Cite("tanaka", locator="3")], note=2)
    document.insert(0, Citation(["none"], note=1))
    document.insert(100, "doe-b")
    document.insert(-1, "mueller")
    document.update()
    assert len(document) == 5
    assert document[0] == "(“A <script>alert(1)</script> page”)"
    assert document[-1] == document[4] == "(Doe 2020b)"
    assert document[1:3] == ["(Doe 2020a)", "(Müller et al. 2019; 田中 n.d., p. 3)"]
    assert list(document) == document[:] and "(Doe 2020b)" in document
    document[1] = "none"
    del document[-1]
    document.move(-1, 0)
    document.update()
    assert document[0] == "(Müller et al. 2019)"
    for index in (4, -5):
        with pytest.raises(IndexError):
            document[index]
        with pytest.raises(IndexError):
            del document[index]
        with pytest.raises(IndexError):
            document[index] = "doe"


def test_edits_must_be_rendered(document: Document) -> None:
    with pytest.raises(RuntimeError, match="update"):
        document.bibliography  # noqa: B018
    document.update()
    assert document.bibliography == []
    document.append("doe")
    for read in (lambda: document[0], lambda: list(document), lambda: document.render("doe")):
        with pytest.raises(RuntimeError, match="update"):
            read()
    changes = document.update()
    assert changes.citations == {0: "(Doe 2020)"} and list(changes.entries) == [0]
    assert document.render("doe", note=1) == "(Doe 2020)"
    # An edit that fails changes nothing.
    with pytest.raises(CiteprocError):
        document.append("unknown")
    assert document[0] == "(Doe 2020)"
    document.append(Cite("doe", suffix="x" * 10_000_000))
    with pytest.raises(CiteprocError) as caught:
        document.update()
    assert caught.value.kind == "limit"
    with pytest.raises(RuntimeError, match="update"):
        document[0]


def test_close(style: Style, locales: list[Locale]) -> None:
    document = Document(style, locales=locales)
    document.close()
    document.close()
    for use in (document.update, lambda: len(document), lambda: document.append("doe")):
        with pytest.raises(ValueError, match="closed"):
            use()


def test_json(document: Document) -> None:
    document.add_references(MappingProxyType({"id": "a", "type": "book", "title": "Ä"}))
    document.add_references({"id": f"b{i}", "type": "book", "title": str(i)} for i in range(2))
    document.add_references('[{"id": "c", "type": "book", "title": "C"}]')
    document.set_uncited(["a", "b0", "b1", "c"])
    document.update()
    assert [entry.id for entry in document.bibliography] == ["a", "b0", "b1", "c"]
    with pytest.raises(TypeError):
        document.add_references([{"id": "a", "type": "book", "title": object()}])
    with pytest.raises(CiteprocError) as caught:
        document.add_references("[")
    assert caught.value.kind == "syntax"
    with pytest.raises(UnicodeEncodeError):
        document.append("\ud800")


def test_render_bibliography(style: Style, locales: list[Locale]) -> None:
    entries = citeprocx.render_bibliography(style, REFERENCES, locales=locales, format="plain")
    assert [entry.id for entry in entries] == ["doe", "doe-b", "mueller", "tanaka", "none"]
    assert entries[0].text == "Doe, Jane. 2020a. On Citations."
    with pytest.raises(CiteprocError) as caught:
        citeprocx.render_bibliography(
            style, REFERENCES, locales=locales, limits=Limits(references=2)
        )
    assert caught.value.kind == "limit"


def test_links_and_labels(locales: list[Locale]) -> None:
    xml = (FILES / "numeric.csl").read_text("utf-8")
    # An entry that has blocks of its own has no left margin.
    linked = Style.parse(xml.replace(' display="block"', ""))
    data = [{"id": i, "type": "book", "title": i, "DOI": f"10.1/{i}"} for i in "ab"]
    target = "https://doi.org/10.1/b"
    for links in (False, True):
        entries = citeprocx.render_bibliography(linked, data, locales=locales, links=links)
        assert [entry.label for entry in entries] == ["[1]", "[2]"]
        assert (f'<a href="{target}">' in entries[1].text) == links
        with Document(linked, locales=locales, format="runs", links=links) as document:
            item = document.render_each(data)[1]
            assert isinstance(item, Rendered)
            found = {run.text: run.link for run in citeprocx.parse_runs(item.text)}
            assert found["10.1/b"] == (target if links else "")


def test_render_each(document: Document, locales: list[Locale]) -> None:
    document.append("doe")
    each = document.render_each(REFERENCES)
    # Two works by Doe from 2020 need no letters if they stand alone.
    assert each[0] == ("(Doe 2020)", "Doe, Jane. 2020. On Citations.", "")
    assert isinstance(each[1], Rendered) and each[1].citation == "(Doe 2020)"
    assert document.render_each([]) == []
    # The edit from above still waits for its update.
    with pytest.raises(RuntimeError, match="update"):
        document[0]
    document.update()
    document.render_each(REFERENCES)
    assert document[0] == "(Doe 2020)" and len(document.bibliography) == 1
    with pytest.raises(CiteprocError) as caught:
        document.render_each("[")
    assert caught.value.kind == "syntax"


def test_render_each_with_limits(style: Style, locales: list[Locale]) -> None:
    data = [{"id": i, "type": "book", "title": i * n} for i, n in (("a", 1), ("b", 99), ("c", 1))]
    with Document(style, locales=locales, limits=Limits(output_bytes=50)) as document:
        first, error, last = document.render_each(data)
    assert isinstance(first, Rendered) and isinstance(last, Rendered)
    assert isinstance(error, LimitError) and error.kind == "limit"
    assert str(error).startswith('reference "b": ')


def test_threads(style: Style, locales: list[Locale]) -> None:
    """Threads share the style, the locales and one of the documents."""
    shared = Document(style, locales=locales)
    shared.add_references(REFERENCES)
    failures: list[BaseException] = []

    def work(note: int) -> None:
        try:
            for _ in range(30):
                shared.append(["doe", "mueller"], note=note)
                shared.update()
                with Document(style, locales=locales) as own:
                    own.add_references(REFERENCES)
                    own.append("doe-b")
                    assert own.update().citations == {0: "(Doe 2020)"}
        except BaseException as error:
            failures.append(error)

    threads = [threading.Thread(target=work, args=(note,)) for note in range(8)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert not failures and len(shared) == 240
    shared.update()
    assert set(shared) == {"(Müller et al. 2019; Doe 2020)"}


@pytest.mark.skipif(sys.platform != "linux", reason="reads /proc")
def test_memory_is_freed(style: Style, locales: list[Locale]) -> None:
    def resident() -> int:
        gc.collect()
        return int(Path("/proc/self/statm").read_text().split()[1]) * 4096

    def work() -> None:
        for _ in range(150):
            Style.from_path(FILES / "notes.csl")
            document = Document(style, locales=locales)
            document.add_references(REFERENCES)
            document.append(["doe", "mueller"])
            document.update()
            assert document.bibliography
            with pytest.raises(CiteprocError):
                document.append("unknown")

    work()
    before = resident()
    for _ in range(4):
        work()
    # Each round would leave about 5 MB behind.
    assert resident() - before < 4_000_000

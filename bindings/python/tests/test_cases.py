"""Runs the cases that all packages have in common."""

import json
from collections.abc import Iterator
from pathlib import Path
from typing import Any

import pytest

import citeprocx
from citeprocx import (
    Citation,
    Cite,
    Document,
    Languages,
    LimitError,
    Limits,
    Locale,
    Style,
    Versions,
)

CASES = Path(__file__).parents[2] / "cases"
FILES = CASES / "files"
VERSIONS = ("persons", "institutions", "titles", "journals", "publishers", "places")


def style_of(case: dict[str, Any], references: Any, limits: Limits) -> Style:
    style = Style.from_path(FILES / case["style"], limits)
    known = case.get("modules", {})
    names = style.modules(references, case.get("lang"))
    return style.with_modules(
        {name: (FILES / known[name]).read_bytes() for name in names if name in known}
    )


def locales_of(case: dict[str, Any]) -> list[Locale]:
    return [Locale.from_path(FILES / name) for name in case["locales"]]


def citation_of(value: dict[str, Any]) -> Citation:
    return Citation([Cite(**cite) for cite in value["cites"]], value["note"])


def languages_of(value: dict[str, Any]) -> Languages:
    def convert(name: str) -> Any:
        return Versions(**value[name]) if name in VERSIONS else value[name]

    return Languages(**{name: convert(name) for name in value})


def error_of(error: citeprocx.CiteprocError) -> dict[str, str]:
    return {"error": error.kind}


def act(document: Document, step: dict[str, Any], references: Any, limits: Limits) -> Any:
    match step:
        case {"do": "add_references", "references": more}:
            document.add_references(more)
        case {"do": "remove_reference", "id": id}:
            document.remove_reference(id)
        case {"do": "set_uncited", "ids": ids}:
            document.set_uncited(ids)
        case {"do": "append", "citation": citation}:
            document.append(citation_of(citation))
        case {"do": "insert", "index": index, "citation": citation}:
            document.insert(index, citation_of(citation))
        case {"do": "replace", "index": index, "citation": citation}:
            document[index] = citation_of(citation)
        case {"do": "remove", "index": index}:
            del document[index]
        case {"do": "move", "from": index, "to": to}:
            document.move(index, to)
        case {"do": "set_note", "index": index, "note": note}:
            document.set_note(index, note)
        case {"do": "set_style"}:
            style = style_of(step, references, limits)
            document.set_style(style, locales=locales_of(step), lang=step.get("lang"))
        case {"do": "render", "citation": citation}:
            return {"text": document.render(citation_of(citation))}
        case {"do": "render_each", "references": more}:
            each = document.render_each(more)
            return {"each": [error_of(x) if isinstance(x, LimitError) else list(x) for x in each]}
        case {"do": "update"}:
            changes = document.update()
            return {
                "citations": [list(pair) for pair in changes.citations.items()],
                "entries": [list(pair) for pair in changes.entries.items()],
                "order": changes.order,
            }
        case _:
            raise AssertionError(f"unknown step {step}")
    return None


def runs(texts: list[str]) -> Iterator[list[Any]]:
    for text in texts:
        yield [
            [run.text, [str(look.name).lower() for look in run.look], run.link]
            for run in citeprocx.parse_runs(text)
        ]


@pytest.mark.parametrize("path", sorted(CASES.glob("*.json")), ids=lambda path: path.stem)
def test_case(path: Path) -> None:
    case = json.loads(path.read_bytes())
    references = json.loads((FILES / case["references"]).read_bytes())
    limits = Limits(**case.get("limits", {}))
    with Document(
        style_of(case, references, limits),
        locales=locales_of(case),
        lang=case.get("lang"),
        format=case.get("format", "html"),
        links=case.get("links", False),
        limits=limits,
    ) as document:
        document.add_references(references)
        if "languages" in case:
            document.set_languages(languages_of(case["languages"]))
        if "abbreviations" in case:
            document.set_abbreviations(case["abbreviations"])
        for step in case["steps"]:
            try:
                answer = act(document, step, references, limits)
            except citeprocx.CiteprocError as error:
                answer = error_of(error)
            assert answer == step.get("expect")
        bibliography = document.bibliography
        assert list(document) == case["citations"]
        assert [list(entry) for entry in bibliography] == case["bibliography"]
        if "runs" in case:
            texts = [*document, *(entry.text for entry in bibliography)]
            assert list(runs(texts)) == case["runs"]

"""Cites two references: ``python cite.py apa.csl locales-en-US.xml``."""

import sys

import citeprocx
from citeprocx.csl_json import Reference

references: list[Reference] = [
    {
        "id": "letters",
        "type": "book",
        "title": "Letters",
        "author": [
            {"family": "Beethoven", "given": "Ludwig", "dropping-particle": "van"},
        ],
        "issued": {"date-parts": [[1810]]},
    },
    {
        "id": "citations",
        "type": "article-journal",
        "title": "On citations",
        "container-title": "Journal of Examples",
        "page": "1-9",
        "issued": {"raw": "2020-05-17"},
    },
]


def main() -> None:
    style = citeprocx.Style.from_path(sys.argv[1])
    locales = [citeprocx.Locale.from_path(path) for path in sys.argv[2:]]
    with citeprocx.Document(style, locales=locales, format="markdown") as document:
        document.add_references(references)
        document.append(citeprocx.Cite("letters", locator="12", prefix="see "))
        document.append("citations")
        # A program that edits a document only has to replace these texts.
        for index, text in document.update().citations.items():
            print(index, text)
        for entry in document.bibliography:
            print(entry.text)


if __name__ == "__main__":
    main()

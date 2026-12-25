"""Puts the styles into the packages: distribute.py SOURCE COMMIT BUNDLED PACKAGES

BUNDLED is a file with the names of the styles that Zotero contains.
"""

import json
import re
import shutil
import sys
import zlib
from pathlib import Path
from xml.etree import ElementTree

NAMESPACE = {"csl": "http://purl.org/net/xbiblio/csl"}
LICENCE = "http://creativecommons.org/licenses/by-sa/3.0/"
ADDRESS = "http://www.zotero.org/styles/"
FORMATS = {"author", "author-date", "label", "note", "numeric"}
# Styles are similar. If the compression can refer to this one, they need a third
# less space. No other one was better in a sample.
DICTIONARY = "american-geophysical-union"


def style_name(path: Path) -> str:
    result = path.name.removesuffix(".csl")
    if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", result):
        sys.exit(f"{path} is no name of a style")
    return result


def entry(path: Path) -> tuple[list[str], str]:
    """The title, language, citation format and fields of a style, and its parent."""
    data = path.read_bytes()
    # Without a document type, there are no entities that could expand.
    if b"<!DOCTYPE" in data:
        sys.exit(f"{path} has a document type")
    style = ElementTree.fromstring(data)
    info = style.find("csl:info", NAMESPACE)
    rights = info.find("csl:rights", NAMESPACE)
    if rights is None or rights.get("license") != LICENCE:
        sys.exit(f"{path} has another licence")
    title = info.findtext("csl:title", "", NAMESPACE).strip()
    categories = info.findall("csl:category", NAMESPACE)
    formats = [c.get("citation-format") for c in categories if c.get("citation-format")]
    fields = " ".join(c.get("field") for c in categories if c.get("field"))
    if (
        not title
        or re.search(r"[\t\n]", title)
        or not formats
        or not FORMATS.issuperset(formats)
    ):
        sys.exit(f"{path} has no title or citation format that can be used")
    parents = [
        link.get("href", "").removeprefix(ADDRESS)
        for link in info.iterfind("csl:link", NAMESPACE)
        if link.get("rel") == "independent-parent"
    ]
    if len(parents) != (path.parent.name == "dependent"):
        sys.exit(f"{path} has {len(parents)} parents")
    # One style names two formats. The first one is that of its class.
    return [title, style.get("default-locale", ""), formats[0], fields], "".join(
        parents
    )


def main(source: Path, commit: str, bundled: Path, packages: Path) -> None:
    files = {style_name(path): path for path in sorted(source.glob("*.csl"))}
    journals = {
        style_name(path): path for path in sorted(source.glob("dependent/*.csl"))
    }
    if len(files) < 2500 or len(journals) < 7000 or files.keys() & journals.keys():
        sys.exit(f"there are {len(files)} styles and {len(journals)} for journals")
    entries = {name: entry(path) for name, path in (files | journals).items()}
    for journal in journals:
        if entries[journal][1] not in files:
            sys.exit(f"the parent of {journal} is missing")
    renamed = json.loads((source / "renamed-styles.json").read_text("utf-8"))
    for old, new in renamed.items():
        if old in entries or new not in entries:
            sys.exit(f"{old} cannot be renamed to {new}")
    zotero = {renamed.get(name, name) for name in bundled.read_text("utf-8").split()}
    if len(zotero) < 10 or not zotero <= files.keys():
        sys.exit(f"Zotero has other styles: {zotero - files.keys()}")

    dictionary = files[DICTIONARY].read_bytes()

    def compress(path: Path) -> bytes:
        compressor = zlib.compressobj(9, zdict=dictionary)
        return compressor.compress(path.read_bytes()) + compressor.flush()

    compressed = {name: compress(path) for name, path in files.items()}

    def write(directory: Path, styles: set[str]) -> int:
        """Writes the files for these styles and all journals that use them."""
        # One file, because thousands of small ones need twice the space on a disk.
        content = bytearray(zlib.compress(dictionary, 9))
        header = f"{commit}\t{len(content)}"
        lines = []
        for name, (columns, parent) in entries.items():
            if name in styles:
                place = f"{len(content)} {len(compressed[name])}"
                content += compressed[name]
            elif parent in styles:
                place = parent
            else:
                continue
            lines.append("\t".join([name, *columns, place]))
        known = {line.split("\t")[0] for line in lines}
        lines += [f"{old}\t{new}" for old, new in renamed.items() if new in known]
        # Sorted by the bytes of the names, for a binary search.
        index = zlib.compress("\n".join([header, *sorted(lines)]).encode(), 9)
        shutil.rmtree(directory, ignore_errors=True)
        directory.mkdir(parents=True)
        (directory / "styles.bin").write_bytes(content)
        (directory / "index.bin").write_bytes(index)
        return len(content) + len(index)

    write(packages / "python/src/citeprocx_styles/data", files.keys())
    write(packages / "js/data", files.keys())
    size = write(packages / "rust/data/all", files.keys())
    small = write(packages / "rust/data/zotero", zotero)
    notice = (packages / "NOTICE").read_text("utf-8")
    notice += f"\nThe styles are those of commit {commit}.\n"
    for package in "python", "js", "rust":
        (packages / package / "NOTICE").write_text(notice, "utf-8", newline="\n")
    print(f"{len(files)} styles and {len(journals)} for journals, {size / 1e6:.1f} MB")
    print(f"{len(zotero)} styles of Zotero, {small / 1e6:.2f} MB")


main(Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]), Path(sys.argv[4]))

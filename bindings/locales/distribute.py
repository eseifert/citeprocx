"""Copies the locale files into the packages: distribute.py SOURCE PACKAGES"""

import json
import re
import shutil
import sys
from pathlib import Path

LICENCE = 'license="http://creativecommons.org/licenses/by-sa/3.0/"'


def main(source: Path, packages: Path) -> None:
    files = {}
    for path in sorted(source.glob("locales-*.xml")):
        lang = path.stem.removeprefix("locales-")
        text = path.read_text(encoding="utf-8")
        if not re.fullmatch(r"[a-z]{2,3}(-[A-Za-z]{2,4})*", lang):
            sys.exit(f"{path.name} is no name of a locale file")
        if LICENCE not in text or "<!DOCTYPE" in text:
            sys.exit(f"{path.name} is not what this script expects")
        files[lang] = path
    if len(files) < 60:
        sys.exit(f"there are only {len(files)} locale files")

    def directory(name: str) -> Path:
        data = packages / name
        shutil.rmtree(data, ignore_errors=True)
        data.mkdir(parents=True)
        return data

    for package, name in {
        "python": "python/src/citeprocx_locales/data",
        "ruby": "ruby/lib/citeprocx/locales",
    }.items():
        data = directory(name)
        for path in files.values():
            shutil.copyfile(path, data / path.name)
        shutil.copyfile(packages / "NOTICE", packages / package / "NOTICE")

    # Modules work everywhere, and bundlers can split them.
    data = directory("js/data")
    imports = []
    for lang, path in files.items():
        text = json.dumps(path.read_text(encoding="utf-8"), ensure_ascii=False)
        (data / f"{lang}.js").write_text(f"export default {text};\n", encoding="utf-8")
        imports.append(f'  "{lang}": () => import("./{lang}.js"),\n')
    index = f"export default {{\n{''.join(imports)}}};\n"
    (data / "index.js").write_text(index, encoding="utf-8")
    shutil.copyfile(packages / "NOTICE", packages / "js/NOTICE")

    data = directory("rust/data")
    entries = []
    for lang, path in files.items():
        shutil.copyfile(path, data / path.name)
        entries.append(f'    ("{lang}", include_bytes!("{path.name}")),\n')
    (data / "files.rs").write_text(f"&[\n{''.join(entries)}]\n", encoding="utf-8")
    shutil.copyfile(packages / "NOTICE", packages / "rust/NOTICE")

    # Java cannot list resources, so there is an index.
    data = directory("java/resources")
    (data / "META-INF").mkdir()
    shutil.copyfile(packages / "NOTICE", data / "META-INF/NOTICE")
    data = directory("java/resources/de/erichseifert/citeprocx/locales")
    for path in files.values():
        shutil.copyfile(path, data / path.name)
    (data / "index.txt").write_text("".join(f"{lang}\n" for lang in files), encoding="utf-8")
    print(f"{len(files)} locale files")


main(Path(sys.argv[1]), Path(sys.argv[2]))

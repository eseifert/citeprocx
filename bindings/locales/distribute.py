"""Copies the locale files into the packages: distribute.py SOURCE PACKAGES"""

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
        data.mkdir()
        return data

    data = directory("python/src/citeprocx_locales/data")
    for path in files.values():
        shutil.copyfile(path, data / path.name)
    shutil.copyfile(packages / "NOTICE", packages / "python/NOTICE")
    print(f"{len(files)} locale files")


main(Path(sys.argv[1]), Path(sys.argv[2]))

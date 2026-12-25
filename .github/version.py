"""Finds or sets the version of all packages, which is the same everywhere.

    version.py          prints it, and fails if one place has another one
    version.py 1.2.3    sets it
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).parents[1]
FULL, MINOR = r"\d+\.\d+\.\d+", r"\d+\.\d+"
# For each file, texts in which VERSION or MINOR stands for the version.
PLACES = {
    "Cargo.toml": ['\n[workspace.package]\nversion = "VERSION"'],
    "Cargo.lock": [
        '\nname = "citeprocx"\nversion = "VERSION"',
        '\nname = "citeprocx-ffi"\nversion = "VERSION"',
        '\nname = "conformance"\nversion = "VERSION"',
    ],
    "fuzz/Cargo.lock": ['\nname = "citeprocx"\nversion = "VERSION"', '\nname = "citeprocx-ffi"\nversion = "VERSION"'],
    "crates/core/README.md": ['\nciteprocx = "MINOR"\n'],
    "crates/ffi/Cargo.toml": ['\nciteprocx = { path = "../core", version = "VERSION" }'],
    "crates/ffi/README.md": ["find_package(citeprocx MINOR REQUIRED)", "`libciteprocx.so.MINOR`"],
    "examples/CMakeLists.txt": ["find_package(citeprocx MINOR REQUIRED)"],
    "conformance/engines.json": ['  "citeprocx": {\n    "language": "Rust",\n    "version": "VERSION"'],
    "bindings/locales/rust/Cargo.toml": [
        '\nversion = "VERSION"\n',
        '\nciteprocx = { path = "../../../crates/core", version = "VERSION" }',
    ],
    "bindings/locales/rust/Cargo.lock": [
        '\nname = "citeprocx"\nversion = "VERSION"',
        '\nname = "citeprocx-locales"\nversion = "VERSION"',
    ],
    "bindings/locales/rust/README.md": ['\nciteprocx = "MINOR"\n', '\nciteprocx-locales = "MINOR"\n'],
    "bindings/python/pyproject.toml": ['locales = ["citeprocx-locales>=VERSION"]'],
    "bindings/python/src/citeprocx/__init__.py": ['\n__version__ = "VERSION"\n'],
    "bindings/locales/python/src/citeprocx_locales/__init__.py": ['\n__version__ = "VERSION"\n'],
    "bindings/js/package.json": ['\n  "version": "VERSION",\n'],
    "bindings/js/package-lock.json": [
        '\n  "version": "VERSION",\n',
        '"name": "citeprocx",\n      "version": "VERSION",\n',
    ],
    "bindings/locales/js/package.json": [
        '\n  "version": "VERSION",\n',
        '"peerDependencies": { "citeprocx": "VERSION" }',
    ],
    "bindings/java/README.md": [
        "<artifactId>citeprocx</artifactId>\n  <version>VERSION</version>",
        "<artifactId>citeprocx-locales</artifactId>\n  <version>VERSION</version>",
    ],
    "bindings/java/pom.xml": ["\n  <version>VERSION</version>\n"],
    "bindings/locales/java/pom.xml": ["\n  <version>VERSION</version>\n", "\n      <version>VERSION</version>\n"],
    "bindings/ruby/lib/citeprocx/version.rb": ['VERSION = "VERSION"'],
    "bindings/locales/ruby/lib/citeprocx/locales.rb": ['VERSION = "VERSION"'],
    "bindings/php/php_citeprocx.h": ['#define PHP_CITEPROCX_VERSION "VERSION"'],
}


def pattern(place: str) -> re.Pattern[str]:
    # The last word is the version, the constants before it have the same name.
    head, name, tail = re.split(r"(VERSION|MINOR)(?!.*(?:VERSION|MINOR))", place, flags=re.DOTALL)
    number = FULL if name == "VERSION" else MINOR
    return re.compile(f"({re.escape(head)})({number})({re.escape(tail)})")


def main() -> None:
    new = sys.argv[1] if len(sys.argv) > 1 else None
    if new and not re.fullmatch(FULL, new):
        sys.exit(f"{new} is no version")
    contents = {file: (ROOT / file).read_text("utf-8") for file in PLACES}
    version = new or pattern(PLACES["Cargo.toml"][0]).search(contents["Cargo.toml"])[2]
    wrong = []
    for file, places in PLACES.items():
        for place in places:
            wanted = version if "VERSION" in place else version.rpartition(".")[0]
            found = [match[2] for match in pattern(place).finditer(contents[file])]
            if len(found) != 1 or (not new and found[0] != wanted):
                wrong.append(f"{file}: {found} instead of {wanted} in {place.strip()!r}")
            contents[file] = pattern(place).sub(rf"\g<1>{wanted}\g<3>", contents[file])
    if wrong:
        sys.exit("\n".join(wrong))
    if new:
        for file, content in contents.items():
            (ROOT / file).write_text(content, "utf-8", newline="\n")
    print(version)


main()

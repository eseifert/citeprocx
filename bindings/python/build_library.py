"""Puts the library into the wheel, and its source into the source package.

It is built with cargo, unless ``CITEPROCX_LIBRARY`` is the path of a finished
one. ``CITEPROCX_PLATFORM`` can name the platform of the wheel then.
"""

import os
import re
import shutil
import subprocess
import sys
import sysconfig
import tempfile
import tomllib
from pathlib import Path

from hatchling.builders.hooks.plugin.interface import BuildHookInterface

HERE = Path(__file__).resolve().parent
# In the source package, everything for cargo is here.
SOURCE = HERE / "rust"
ROOT = SOURCE if SOURCE.is_dir() else HERE.parents[1]
CRATES = ("crates/core", "crates/ffi")
# What cargo builds and what the package loads, by the suffix of the library.
NAMES = {
    ".so": ("libciteprocx_ffi.so", "libciteprocx.so"),
    ".dylib": ("libciteprocx_ffi.dylib", "libciteprocx.dylib"),
    ".dll": ("citeprocx_ffi.dll", "citeprocx.dll"),
}
SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")


def build() -> Path:
    if shutil.which("cargo") is None:
        sys.exit(
            "citeprocx has no wheel for this platform and has to be compiled. "
            "Install Rust first, for example from https://rustup.rs"
        )
    options = ["--profile", "release-package", "--crate-type", "cdylib", "--locked"]
    command = ["cargo", "rustc", "--package", "citeprocx-ffi", *options]
    subprocess.run(command, cwd=ROOT, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    return ROOT / target / "release-package" / NAMES[SUFFIX][0]


def workspace() -> str:
    """The workspace without the members that the package does not need."""
    text = (ROOT / "Cargo.toml").read_text("utf-8")
    members = ", ".join(f'"{crate}"' for crate in CRATES)
    text, count = re.subn(r"(?m)^members = .*\nexclude = .*$", f"members = [{members}]", text)
    if count != 1:
        raise ValueError("Cargo.toml has another form than expected")
    return text


def lock() -> str:
    """The lock file without the packages that nobody needs then.

    Cargo would remove them itself, which ``--locked`` forbids.
    """
    text = (ROOT / "Cargo.lock").read_text("utf-8")
    head, *blocks = text.split("[[package]]\n")
    packages = [tomllib.loads(block) for block in blocks]
    needed, names = set(), ["citeprocx-ffi"]
    while names:
        # If there are several versions, the name has the version behind it.
        name, *version = names.pop().split()[:2]
        for index, package in enumerate(packages):
            is_meant = package["name"] == name and version in ([], [package["version"]])
            if is_meant and index not in needed:
                needed.add(index)
                names += package.get("dependencies", [])
    return "[[package]]\n".join([head, *(blocks[index] for index in sorted(needed))])


class Hook(BuildHookInterface):
    def initialize(self, version: str, build_data: dict) -> None:
        if self.target_name == "sdist":
            self.add_source(build_data["force_include"])
        else:
            self.add_library(build_data)

    def finalize(self, version: str, build_data: dict, artifact_path: str) -> None:
        if self.target_name == "sdist":
            self.written.cleanup()

    def add_source(self, files: dict[str, str]) -> None:
        self.written = tempfile.TemporaryDirectory()
        for name, text in {"Cargo.toml": workspace(), "Cargo.lock": lock()}.items():
            path = Path(self.written.name, name)
            path.write_text(text, "utf-8", newline="\n")
            files[str(path)] = f"rust/{name}"
        for crate in CRATES:
            for name in ("Cargo.toml", "README.md", "src"):
                files[str(ROOT / crate / name)] = f"rust/{crate}/{name}"

    def add_library(self, build_data: dict) -> None:
        platform = os.environ.get("CITEPROCX_PLATFORM", sysconfig.get_platform())
        given = os.environ.get("CITEPROCX_LIBRARY")
        library = Path(given) if given else build()
        package = Path(self.root, "src", "citeprocx")
        for _, name in NAMES.values():
            (package / name).unlink(missing_ok=True)
        shutil.copyfile(library, package / NAMES[library.suffix][1])
        build_data["pure_python"] = False
        build_data["tag"] = f"py3-none-{platform.replace('-', '_').replace('.', '_')}"

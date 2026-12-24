"""Puts the library into the wheel.

It is built with cargo, unless ``CITEPROCX_LIBRARY`` is the path of a finished
one. ``CITEPROCX_PLATFORM`` can name the platform of the wheel then.
"""

import os
import shutil
import subprocess
import sys
import sysconfig
from pathlib import Path

from hatchling.builders.hooks.plugin.interface import BuildHookInterface

ROOT = Path(__file__).resolve().parents[2]
# What cargo builds and what the package loads, by the suffix of the library.
NAMES = {
    ".so": ("libciteprocx_ffi.so", "libciteprocx.so"),
    ".dylib": ("libciteprocx_ffi.dylib", "libciteprocx.dylib"),
    ".dll": ("citeprocx_ffi.dll", "citeprocx.dll"),
}
SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")


def build() -> Path:
    options = ["--profile", "release-package", "--crate-type", "cdylib", "--locked"]
    command = ["cargo", "rustc", "--package", "citeprocx-ffi", *options]
    subprocess.run(command, cwd=ROOT, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    return ROOT / target / "release-package" / NAMES[SUFFIX][0]


class Hook(BuildHookInterface):
    def initialize(self, version: str, build_data: dict) -> None:
        platform = os.environ.get("CITEPROCX_PLATFORM", sysconfig.get_platform())
        given = os.environ.get("CITEPROCX_LIBRARY")
        library = Path(given) if given else build()
        package = Path(self.root, "src", "citeprocx")
        for _, name in NAMES.values():
            (package / name).unlink(missing_ok=True)
        shutil.copyfile(library, package / NAMES[library.suffix][1])
        build_data["pure_python"] = False
        build_data["tag"] = f"py3-none-{platform.replace('-', '_').replace('.', '_')}"

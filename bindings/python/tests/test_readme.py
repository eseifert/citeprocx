"""Runs the quick start of the README."""

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).parents[1]
FILES = ROOT.parent / "cases" / "files"


def test_quick_start(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    pytest.importorskip("citeprocx_locales")
    (tmp_path / "apa.csl").write_bytes((FILES / "author-date.csl").read_bytes())
    monkeypatch.chdir(tmp_path)
    blocks = re.findall(r"```python\n(.*?)```", (ROOT / "README.md").read_text("utf-8"), re.DOTALL)
    assert len(blocks) == 1
    exec(compile(blocks[0], "README.md", "exec"), {})
    entry = "Doe, Jane. 2020. <i>On Citations</i>."
    assert capsys.readouterr().out.splitlines() == [entry, "0 (Doe 2020, p. 12)", entry]

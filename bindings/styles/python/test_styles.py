import re
from pathlib import Path

import pytest

import citeprocx_styles
from citeprocx_styles import Info


def test_find() -> None:
    assert citeprocx_styles.find("nature-genetics") == Info(
        "nature-genetics", "Nature Genetics", "en-GB", "nature", "numeric", ("biology", "medicine")
    )
    # The name before the 18th edition.
    chicago = citeprocx_styles.find("chicago-note-bibliography")
    assert chicago.name in citeprocx_styles.available()
    assert chicago.parent is None
    for unknown in ("", "APA", "../data/index", "apa.csl"):
        with pytest.raises(KeyError):
            citeprocx_styles.find(unknown)
        with pytest.raises(KeyError):
            citeprocx_styles.read(unknown)


def test_all_styles_can_be_read() -> None:
    names = citeprocx_styles.available()
    assert len(names) > 10_000
    assert list(names) == sorted(names)
    for name in names:
        info = citeprocx_styles.find(name)
        assert info.name == name
        assert info.title
        assert info.citation_format in {"author", "author-date", "label", "note", "numeric"}
        if info.parent:
            assert citeprocx_styles.find(info.parent).parent is None
        else:
            identifier = re.search(rb"<id>\s*(.+?)\s*</id>", citeprocx_styles.read(name))
            assert identifier, name
    assert citeprocx_styles.read("nature-genetics") == citeprocx_styles.read("nature")


def test_all_styles_can_be_used() -> None:
    citeprocx = pytest.importorskip("citeprocx")
    for name in citeprocx_styles.available():
        info = citeprocx_styles.find(name)
        if info.parent is None:
            style = citeprocx.Style.parse(citeprocx_styles.read(name))
            assert (style.title, style.parent) == (info.title, None)


def test_quick_start(capsys: pytest.CaptureFixture[str]) -> None:
    pytest.importorskip("citeprocx_locales")
    readme = Path(__file__).with_name("README.md").read_text("utf-8")
    (code,) = re.findall(r"```python\n(.*?)```", readme, re.DOTALL)
    exec(compile(code, "README.md", "exec"), {})
    assert "Doe" in capsys.readouterr().out

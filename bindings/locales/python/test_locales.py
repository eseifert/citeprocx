import pytest

import citeprocx
import citeprocx_locales


def test_all_files_can_be_used() -> None:
    languages = citeprocx_locales.available()
    assert {"en-US", "de-AT", "sr-Cyrl-RS"} <= set(languages)
    assert list(languages) == sorted(languages)
    for lang in languages:
        assert citeprocx.Locale.parse(citeprocx_locales.read(lang)).lang == lang
    for unknown in ("xx-XX", "../data/locales-en-US"):
        with pytest.raises(KeyError):
            citeprocx_locales.read(unknown)


def test_for_style() -> None:
    style = citeprocx.Style.parse(
        '<style xmlns="http://purl.org/net/xbiblio/csl" class="note" version="1.0">'
        "<info><id>a</id><title>A</title></info>"
        "<citation><layout><text term='and'/></layout></citation></style>"
    )
    locales = citeprocx_locales.for_style(style, "de-AT")
    assert [locale.lang for locale in locales] == ["de-AT", "de-DE", "en-US"]
    assert citeprocx_locales.for_style(style, "de-AT")[0] is locales[0]

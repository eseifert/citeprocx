//! Attributes that styles and locales share, and helpers to read them.

use crate::error::{Error, Result, quote};
use crate::vocab::words;
use crate::xml::Attribute;

words! {
FontStyle {
    Normal = "normal",
    Italic = "italic",
    Oblique = "oblique",
}
}

words! {
FontVariant {
    Normal = "normal",
    SmallCaps = "small-caps",
}
}

words! {
FontWeight {
    Normal = "normal",
    Bold = "bold",
    Light = "light",
}
}

words! {
TextDecoration {
    None = "none",
    Underline = "underline",
}
}

words! {
VerticalAlign {
    Baseline = "baseline",
    Sup = "sup",
    Sub = "sub",
}
}

words! {
TextCase {
    Lowercase = "lowercase",
    Uppercase = "uppercase",
    CapitalizeFirst = "capitalize-first",
    CapitalizeAll = "capitalize-all",
    Title = "title",
    Sentence = "sentence",
    /// CSL-M: undoes the case set by an outer element.
    Normal = "normal",
}
}

words! {
Display {
    Block = "block",
    LeftMargin = "left-margin",
    RightInline = "right-inline",
    Indent = "indent",
}
}

/// How a piece of output looks. `None` leaves the choice to outer elements.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Format {
    pub font_style: Option<FontStyle>,
    pub font_variant: Option<FontVariant>,
    pub font_weight: Option<FontWeight>,
    pub text_decoration: Option<TextDecoration>,
    pub vertical_align: Option<VerticalAlign>,
    pub text_case: Option<TextCase>,
    pub display: Option<Display>,
    pub quotes: bool,
    pub strip_periods: bool,
}

impl Format {
    /// Reads one attribute. Returns whether it was one of these.
    pub fn read(&mut self, a: &Attribute) -> Result<bool> {
        match a.name {
            "font-style" => self.font_style = Some(word(a, FontStyle::parse)?),
            "font-variant" => self.font_variant = Some(word(a, FontVariant::parse)?),
            "font-weight" => self.font_weight = Some(word(a, FontWeight::parse)?),
            "text-decoration" => self.text_decoration = Some(word(a, TextDecoration::parse)?),
            "vertical-align" => self.vertical_align = Some(word(a, VerticalAlign::parse)?),
            "text-case" => self.text_case = Some(word(a, TextCase::parse)?),
            "display" => self.display = Some(word(a, Display::parse)?),
            "quotes" => self.quotes = flag(a)?,
            "strip-periods" => self.strip_periods = flag(a)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Whether it marks the text in no way. This holds for most elements.
    pub fn is_plain(&self) -> bool {
        self.font_style.is_none()
            & self.font_variant.is_none()
            & self.font_weight.is_none()
            & self.text_decoration.is_none()
            & self.vertical_align.is_none()
            & self.display.is_none()
            & !self.quotes
    }

    /// Fills the gaps from another format.
    pub fn or(&self, other: &Self) -> Self {
        Format {
            font_style: self.font_style.or(other.font_style),
            font_variant: self.font_variant.or(other.font_variant),
            font_weight: self.font_weight.or(other.font_weight),
            text_decoration: self.text_decoration.or(other.text_decoration),
            vertical_align: self.vertical_align.or(other.vertical_align),
            text_case: self.text_case.or(other.text_case),
            display: self.display.or(other.display),
            quotes: self.quotes || other.quotes,
            strip_periods: self.strip_periods || other.strip_periods,
        }
    }
}

fn invalid(a: &Attribute) -> Error {
    let message = format!(
        "invalid value {} for attribute {}",
        quote(&a.value),
        quote(a.name)
    );
    Error::invalid(a.offset, message)
}

/// Reads an attribute that must be one of a list of words.
pub fn word<T>(a: &Attribute, parse: impl Fn(&str) -> Option<T>) -> Result<T> {
    parse(a.value.trim()).ok_or_else(|| invalid(a))
}

pub fn flag(a: &Attribute) -> Result<bool> {
    word(a, |value| match value {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    })
}

/// Reads a count. Values that no name list can reach are lowered to the
/// largest one that can be stored.
pub fn count(a: &Attribute) -> Result<u16> {
    word(a, |value| {
        let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| value.parse().unwrap_or(u16::MAX))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attribute<'a>(name: &'a str, value: &'a str) -> Attribute<'a> {
        Attribute {
            name,
            value: value.into(),
            offset: 7,
        }
    }

    #[test]
    fn reads_formatting_attributes() {
        let mut format = Format::default();
        assert_eq!(format.read(&attribute("font-style", " italic ")), Ok(true));
        assert_eq!(format.read(&attribute("quotes", "1")), Ok(true));
        assert_eq!(format.read(&attribute("prefix", "(")), Ok(false));
        let expected = Format {
            font_style: Some(FontStyle::Italic),
            quotes: true,
            ..Format::default()
        };
        assert_eq!(format, expected);
        let error = format
            .read(&attribute("font-style", "slanted"))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            r#"invalid value "slanted" for attribute "font-style" at byte 7"#
        );
    }

    #[test]
    fn reads_counts() {
        let read = |value| count(&attribute("et-al-min", value)).ok();
        assert_eq!(read("3 "), Some(3));
        assert_eq!(read("99999999999999999999"), Some(u16::MAX));
        assert_eq!([read("-1"), read("+1"), read("")], [None; 3]);
    }
}

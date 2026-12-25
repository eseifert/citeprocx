#![doc = include_str!("../README.md")]

use std::fmt;
use std::sync::OnceLock;

use miniz_oxide::inflate::core::{DecompressorOxide, decompress, inflate_flags};
use miniz_oxide::inflate::{TINFLStatus, decompress_to_vec_zlib};

#[cfg(feature = "all")]
macro_rules! data {
    ($file:literal) => {
        include_bytes!(concat!("../data/all/", $file))
    };
}
#[cfg(not(feature = "all"))]
macro_rules! data {
    ($file:literal) => {
        include_bytes!(concat!("../data/zotero/", $file))
    };
}
static INDEX: &[u8] = data!("index.bin");
static STYLES: &[u8] = data!("styles.bin");

/// What is known about a style without reading it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Info {
    /// The current name, such as `nature-genetics`.
    pub name: &'static str,
    pub title: &'static str,
    /// The language of the style, for the argument `lang` of a document.
    pub lang: Option<&'static str>,
    /// The name of the style that this one uses under its own title, if any.
    pub parent: Option<&'static str>,
    /// `author-date`, `numeric`, `note`, `author` or `label`.
    pub citation_format: &'static str,
    fields: &'static str,
    place: &'static str,
}

impl Info {
    /// The scientific fields in the terms of CSL. Many styles name none.
    pub fn fields(&self) -> impl Iterator<Item = &'static str> + use<> {
        self.fields.split_ascii_whitespace()
    }
}

/// There is no style with this name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownStyle(String);

impl fmt::Display for UnknownStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no style {:?}", self.0)?;
        if cfg!(not(feature = "all")) {
            f.write_str(" among those of Zotero, which are all without the feature `all`")?;
        }
        Ok(())
    }
}

impl std::error::Error for UnknownStyle {}

/// The names of all styles, such as `apa`, without former ones.
pub fn available() -> impl Iterator<Item = &'static str> {
    let names = index().rows.iter().filter_map(|row| row.split_once('\t'));
    names.filter_map(|(name, row)| row.contains('\t').then_some(name))
}

/// The style with this name, which can be a former one.
pub fn find(name: &str) -> Result<Info, UnknownStyle> {
    let current = match row(name) {
        Some((_, new)) if !new.contains('\t') => new,
        _ => name,
    };
    row(current)
        .and_then(|(name, row)| info(name, row))
        .ok_or_else(|| UnknownStyle(name.into()))
}

/// The XML of a style, or of its parent if it has one.
pub fn read(name: &str) -> Result<Vec<u8>, UnknownStyle> {
    let style = find(name)?;
    let source = match style.parent {
        Some(parent) => find(parent)?,
        None => style,
    };
    part(source.place).ok_or_else(|| UnknownStyle(name.into()))
}

struct Index {
    /// A name and the other columns of the style, or the new name. They are sorted.
    rows: Vec<&'static str>,
    dictionary: Vec<u8>,
}

fn index() -> &'static Index {
    static TEXT: OnceLock<String> = OnceLock::new();
    static INDEX_OF_TEXT: OnceLock<Index> = OnceLock::new();
    INDEX_OF_TEXT.get_or_init(|| {
        // The files are part of this crate, and the tests read all of them.
        let text = TEXT.get_or_init(|| {
            let text = decompress_to_vec_zlib(INDEX).expect("a compressed index");
            String::from_utf8(text).expect("an index in UTF-8")
        });
        let mut rows = text.split('\n');
        let length = rows.next().and_then(|header| header.split('\t').nth(1));
        let length: usize = length.and_then(|l| l.parse().ok()).expect("a header");
        Index {
            rows: rows.collect(),
            dictionary: decompress_to_vec_zlib(&STYLES[..length]).expect("a dictionary"),
        }
    })
}

fn row(name: &str) -> Option<(&'static str, &'static str)> {
    let rows = &index().rows;
    let found = rows.binary_search_by_key(&name, |row| row.split('\t').next().unwrap_or(row));
    rows.get(found.ok()?)?.split_once('\t')
}

fn info(name: &'static str, row: &'static str) -> Option<Info> {
    let mut columns = row.split('\t');
    let mut next = || columns.next();
    let (title, lang, citation_format, fields, place) =
        (next()?, next()?, next()?, next()?, next()?);
    Some(Info {
        name,
        title,
        lang: (!lang.is_empty()).then_some(lang),
        parent: (!place.contains(' ')).then_some(place),
        citation_format,
        fields,
        place,
    })
}

/// Reads an offset and a length, and decompresses this part of the file.
fn part(place: &str) -> Option<Vec<u8>> {
    let (offset, length) = place.split_once(' ')?;
    let (offset, length): (usize, usize) = (offset.parse().ok()?, length.parse().ok()?);
    // The header of zlib and the checksum of the dictionary have six bytes. The
    // checksum of the style has four.
    let mut data = STYLES.get(offset..)?.get(6..length)?;
    let mut decompressor = DecompressorOxide::new();
    // Copies of earlier bytes can go back into the dictionary.
    let start = index().dictionary.len();
    let mut xml = index().dictionary.clone();
    let mut end = start;
    loop {
        xml.resize(xml.len() + 8 * length, 0);
        let flags = inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
        let (status, read, written) = decompress(&mut decompressor, data, &mut xml, end, flags);
        data = data.get(read..)?;
        end += written;
        match status {
            TINFLStatus::Done => break,
            TINFLStatus::HasMoreOutput => {}
            _ => return None,
        }
    }
    xml.truncate(end);
    xml.drain(..start);
    xml.shrink_to_fit();
    Some(xml)
}

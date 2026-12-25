//! CSL-M: modules with the macros for single jurisdictions.
//!
//! A style calls macros such as `juris-main`. For a reference that belongs to
//! a jurisdiction, those of its module take their place. The macros of all
//! modules stand behind those of the style in the same arrays, so rendering
//! only has to choose another macro.

use std::collections::BTreeSet;

use crate::error::{Error, Limits, Result, quote};
use crate::lang::Lang;
use crate::locale::Locale;
use crate::reference::Reference;
use crate::style::Style;
use crate::vocab::{ItemType, ItemTypes, Variable};

/// The macros that a module can replace.
pub const ROLES: [&str; 9] = [
    "juris-pretitle",
    "juris-title",
    "juris-main",
    "juris-tail",
    "juris-pretitle-short",
    "juris-title-short",
    "juris-main-short",
    "juris-tail-short",
    "juris-locator",
];

/// Types that a module is for if it does not list any.
const DEFAULT_TYPES: [ItemType; 8] = [
    ItemType::Bill,
    ItemType::Gazette,
    ItemType::Hearing,
    ItemType::LegalCase,
    ItemType::Legislation,
    ItemType::Patent,
    ItemType::Regulation,
    ItemType::Report,
];

/// Types that belong to the United States if they name no jurisdiction.
const AMERICAN_TYPES: [ItemType; 5] = [
    ItemType::Bill,
    ItemType::Gazette,
    ItemType::LegalCase,
    ItemType::Legislation,
    ItemType::Regulation,
];

/// The module for every jurisdiction that has none.
const LAST: &str = "us";

const MAX_MODULES: usize = 255;
/// Longer codes have no module. Real ones have less than 40 bytes.
const MAX_CODE: usize = 128;
/// Further variants in the preferences of a style are not looked at.
const MAX_VARIANTS: usize = 16;
/// How many modules can refer to another one in a row.
const MAX_HOPS: usize = 4;

/// The number of a macro in [`ROLES`].
pub fn role(name: &str) -> Option<u8> {
    let index = ROLES.iter().position(|role| *role == name)?;
    Some(index as u8)
}

#[derive(Clone, Debug)]
pub struct Module {
    /// As in [`Style::modules`].
    pub name: Box<str>,
    pub types: ItemTypes,
    /// The code of the jurisdiction to look at if this one does not fit.
    pub fallback: Option<Box<str>>,
    /// The index of the macro for each role.
    pub macros: [Option<u32>; ROLES.len()],
}

impl Module {
    /// `types` is the list in the module, if it has one.
    pub fn new(name: &str, types: Option<&str>, fallback: Option<&str>) -> Self {
        let default = || {
            let mut types = ItemTypes::default();
            DEFAULT_TYPES.into_iter().for_each(|t| types.insert(t));
            types
        };
        Module {
            name: name.into(),
            types: types.map_or_else(default, ItemTypes::parse),
            fallback: fallback.and_then(code).map(Into::into),
            macros: [None; ROLES.len()],
        }
    }
}

/// The form of a jurisdiction in the name of a module, `us+ny` for `us:ny`.
/// There is none if it is not safe in the name of a file.
fn code(jurisdiction: &str) -> Option<String> {
    let jurisdiction = jurisdiction.trim();
    let is_part = |part: &str| {
        let is_known = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '_';
        part.starts_with(|c: char| c.is_ascii_alphanumeric()) && part.chars().all(is_known)
    };
    if jurisdiction.len() > MAX_CODE || !jurisdiction.split(':').all(is_part) {
        return None;
    }
    Some(jurisdiction.replace(':', "+").to_ascii_lowercase())
}

/// The code of a jurisdiction for a reference.
fn code_of(reference: &Reference) -> Option<String> {
    let jurisdiction = reference.plain(Variable::Jurisdiction).trim();
    if !jurisdiction.is_empty() {
        return code(jurisdiction);
    }
    default_jurisdiction(reference).map(str::to_owned)
}

/// The jurisdiction of a reference that does not name one.
pub fn default_jurisdiction(reference: &Reference) -> Option<&'static str> {
    let is_american = AMERICAN_TYPES.contains(&reference.item_type?);
    is_american.then_some(LAST)
}

/// Whether a reference belongs to a jurisdiction, even if it does not say so.
pub fn has_jurisdiction(reference: &Reference) -> bool {
    default_jurisdiction(reference).is_some()
        || !reference.plain(Variable::Jurisdiction).trim().is_empty()
}

/// The code itself, those of the larger jurisdictions around it, and the one
/// for all others.
fn chain(code: &str) -> impl Iterator<Item = &str> {
    let codes = std::iter::successors(Some(code), |code| Some(code.rsplit_once('+')?.0));
    let is_known = code.split('+').next() == Some(LAST);
    codes.chain((!is_known).then_some(LAST))
}

/// The names of the modules for one code, the best one first. In published
/// styles the last variant is the most specific one.
fn names<'c>(code: &'c str, preference: &'c str) -> impl Iterator<Item = String> + 'c {
    let is_variant = |v: &&str| v.len() <= MAX_CODE && v.chars().all(|c| c.is_ascii_alphanumeric());
    let variants = preference.split_ascii_whitespace().rev();
    let variants = variants.take(MAX_VARIANTS).filter(is_variant);
    let variants = variants.map(move |variant| format!("{code}-{variant}"));
    variants.chain(std::iter::once_with(|| code.to_owned()))
}

/// Finds the module for a reference. `miss` gets the names of all modules
/// that would come before it, but are not there.
fn find<'s>(
    modules: &'s [Module],
    preference: &str,
    reference: &Reference,
    mut miss: impl FnMut(String),
) -> Option<&'s Module> {
    let item_type = reference.item_type?;
    let code = code_of(reference)?;
    for code in chain(&code) {
        let mut next = Some(code);
        for _ in 0..=MAX_HOPS {
            let Some(code) = next.take() else {
                break;
            };
            for name in names(code, preference) {
                match modules.binary_search_by(|module| (*module.name).cmp(&name)) {
                    Err(_) => miss(name),
                    Ok(index) => {
                        let module = modules.get(index)?;
                        if module.types.contains(item_type) {
                            return Some(module);
                        }
                        next = next.or(module.fallback.as_deref());
                    }
                }
            }
        }
    }
    None
}

impl Style {
    /// CSL-M: the names of the modules that could hold the rules for these
    /// references and were not added yet, such as `us+ny` or `at-LegCit`. The
    /// module `us` is also the last choice for other jurisdictions.
    ///
    /// The names contain only ASCII letters, digits and `.`, `_`, `+` and `-`,
    /// and start with a letter or digit. The published modules are in files
    /// such as `juris-us+ny.csl`. Load those that exist, pass them to
    /// [`Style::add_module`], and ask again, as a module can refer to another
    /// one. A missing module is no error.
    ///
    /// `lang` is the language of the document as in [`Style::locales`].
    pub fn modules<'r>(
        &self,
        lang: Option<&str>,
        references: impl IntoIterator<Item = &'r Reference>,
    ) -> Vec<String> {
        let mut names = BTreeSet::new();
        if self.macros.iter().any(|m| m.role.is_some()) {
            let lang = lang.and_then(Lang::parse);
            let lang = lang.or_else(|| self.default_locale.clone());
            let locale = Locale::merge(&lang.unwrap_or_default(), &self.locales, &[]);
            let mut miss = |name| _ = names.insert(name);
            for reference in references {
                let preference = locale.jurisdiction_preference();
                find(&self.modules, preference, reference, &mut miss);
            }
        }
        names.into_iter().collect()
    }

    /// CSL-M: adds the module with one of the names from [`Style::modules`].
    /// If this fails, the style works as before.
    pub fn add_module(&mut self, name: &str, xml: &[u8], limits: &Limits) -> Result<()> {
        if self.modules.len() >= MAX_MODULES {
            return Err(Error::limit(0, format!("more than {MAX_MODULES} modules")));
        }
        let place = self.modules.binary_search_by(|m| (*m.name).cmp(name));
        let Err(place) = place else {
            let message = format!("the module {} was added before", quote(name));
            return Err(Error::request(message));
        };
        let module = crate::compile::module(self, name, xml, limits)?;
        self.modules.insert(place, module);
        Ok(())
    }

    pub(crate) fn module(&self, preference: &str, reference: &Reference) -> Option<&Module> {
        if self.modules.is_empty() {
            return None;
        }
        find(&self.modules, preference, reference, |_| ())
    }
}

#[cfg(test)]
mod tests;

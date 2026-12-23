use std::ffi::c_char;

use citeprocx::{Limits, Reference};

use crate::boundary::{Out, bytes, free, guard, guard_value, handle, handle_mut, text};
use crate::error::{Failure, cpx_error, cpx_status};
use crate::limits::{cpx_limits, limits_of};
use crate::texts::cpx_texts;

mod json;

use json::{Date, Name, Value};

/// A list of references.
pub struct cpx_references {
    pub(crate) list: Vec<Reference>,
    pub(crate) limits: Limits,
}

/// A reference that is put together field by field, for programs that have no
/// CSL-JSON.
pub struct cpx_reference {
    id: String,
    item_type: String,
    fields: Vec<(String, Value)>,
}

impl cpx_reference {
    fn set(&mut self, variable: &str, value: Value) {
        match self.fields.iter_mut().find(|(known, _)| known == variable) {
            Some((_, field)) => *field = value,
            None => self.fields.push((variable.to_owned(), value)),
        }
    }

    fn add_name(&mut self, variable: &str, name: Name) {
        // The name that was added last stays the last one of all fields.
        let place = self.fields.iter().position(|(known, _)| known == variable);
        let mut names = match place.map(|place| self.fields.remove(place)) {
            Some((_, Value::Names(names))) => names,
            _ => Vec::new(),
        };
        names.push(name);
        self.fields.push((variable.to_owned(), Value::Names(names)));
    }

    fn last_name(&mut self) -> Option<&mut Name> {
        let names = self
            .fields
            .iter_mut()
            .rev()
            .find_map(|(_, value)| match value {
                Value::Names(names) => Some(names),
                _ => None,
            });
        names?.last_mut()
    }
}

/// Part of a name: a particle that is left out if only the family name is
/// shown, such as "von" in "Ludwig von Beethoven".
pub const CPX_NAME_DROPPING_PARTICLE: i32 = 0;
/// Part of a name: a particle that always stays, such as "de" in "Willem de
/// Kooning".
pub const CPX_NAME_NON_DROPPING_PARTICLE: i32 = 1;
/// Part of a name: a suffix such as "Jr.".
pub const CPX_NAME_SUFFIX: i32 = 2;

/// Reads a CSL-JSON array of references, or a single one. `limits` can be null
/// for the defaults.
///
/// Values that make no sense for their variable are left out. Malformed JSON
/// and references without an `id` are errors.
///
/// # Safety
///
/// `json` must point to `length` bytes, `limits` must be null or limits that
/// were not freed, `references` must be valid for writing, and `error` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_references_parse(
    json: *const c_char,
    length: usize,
    limits: *const cpx_limits,
    references: *mut *mut cpx_references,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(references)?;
            let limits = limits_of(limits);
            let list = Reference::parse_all(bytes(json, length)?, &limits)?;
            out.set(cpx_references { list, limits });
            Ok(())
        })
    }
}

/// Returns an empty list, to fill it with `cpx_references_add`. `limits` can be
/// null for the defaults. Free it with `cpx_references_free`.
///
/// # Safety
///
/// `limits` must be null or limits that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_references_new(limits: *const cpx_limits) -> *mut cpx_references {
    let new = || {
        // SAFETY: the caller guarantees it.
        let limits = unsafe { limits_of(limits) };
        let list = Vec::new();
        Box::into_raw(Box::new(cpx_references { list, limits }))
    };
    guard_value(std::ptr::null_mut(), new)
}

/// Adds a copy of a reference to a list. It can be changed and added again.
///
/// # Safety
///
/// `references` must be a list and `reference` a reference that were not freed,
/// and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_references_add(
    references: *mut cpx_references,
    reference: *const cpx_reference,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let (references, reference) = (handle_mut(references)?, handle(reference)?);
            let most = references.limits.references;
            if references.list.len() >= most {
                return Err(Failure::limit(format!("more than {most} references")));
            }
            // This way, both kinds of input follow the same rules.
            let json = json::write(&reference.id, &reference.item_type, &reference.fields);
            let new = Reference::parse_all(json.as_bytes(), &references.limits)?;
            references.list.extend(new);
            Ok(())
        })
    }
}

/// Lists the `id` of each reference. Cites name references by it.
///
/// # Safety
///
/// `references` must be a list that was not freed, `ids` valid for writing, and
/// `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_references_ids(
    references: *const cpx_references,
    ids: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(ids)?;
            out.set(handle(references)?.list.iter().map(Reference::id).collect());
            Ok(())
        })
    }
}

/// Frees a list. Documents to which it was added do not need it any more. Null
/// is ignored.
///
/// # Safety
///
/// `references` must be null or a list that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_references_free(references: *mut cpx_references) {
    // SAFETY: the caller guarantees it.
    unsafe { free(references) };
}

/// Starts a reference with its `id` and its type, such as `article-journal`.
///
/// # Safety
///
/// `id` and `item_type` must point to as many bytes as their lengths say,
/// `reference` must be valid for writing, and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_new(
    id: *const c_char,
    id_length: usize,
    item_type: *const c_char,
    item_type_length: usize,
    reference: *mut *mut cpx_reference,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(reference)?;
            out.set(cpx_reference {
                id: text(id, id_length)?.to_owned(),
                item_type: text(item_type, item_type_length)?.to_owned(),
                fields: Vec::new(),
            });
            Ok(())
        })
    }
}

/// Sets a variable of CSL-JSON, such as `title` or `volume`, to a text. This
/// replaces its old value. Dates can be written as `2020-05-17`, `2020/2021` or
/// `~2020`; any other text is shown as it is.
///
/// As in CSL-JSON, a variable that CSL does not know has no effect.
///
/// # Safety
///
/// `reference` must be a reference that was not freed, `variable` and `value`
/// must point to as many bytes as their lengths say, and `error` must be null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_set(
    reference: *mut cpx_reference,
    variable: *const c_char,
    variable_length: usize,
    value: *const c_char,
    value_length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let value = Value::Text(text(value, value_length)?.to_owned());
            handle_mut(reference)?.set(text(variable, variable_length)?, value);
            Ok(())
        })
    }
}

/// Sets a variable such as `issued` to a date. A month or day of zero is not
/// known. Months from 13 to 16 are the seasons from spring to winter. Years
/// before Christ are negative.
///
/// # Safety
///
/// As for `cpx_reference_set`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_set_date(
    reference: *mut cpx_reference,
    variable: *const c_char,
    variable_length: usize,
    year: i32,
    month: i32,
    day: i32,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let date = Date {
                start: [year, month, day],
                end: None,
            };
            let variable = text(variable, variable_length)?;
            handle_mut(reference)?.set(variable, Value::Date(date));
            Ok(())
        })
    }
}

/// Sets the end of a date, which must have been set before. A year of zero means
/// that the range has not ended yet.
///
/// # Safety
///
/// As for `cpx_reference_set`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_set_date_end(
    reference: *mut cpx_reference,
    variable: *const c_char,
    variable_length: usize,
    year: i32,
    month: i32,
    day: i32,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let variable = text(variable, variable_length)?;
            let mut fields = handle_mut(reference)?.fields.iter_mut();
            let date = fields.find(|(known, _)| known == variable);
            let Some((_, Value::Date(date))) = date else {
                return Err(Failure::argument(format!("{variable:?} has no date")));
            };
            date.end = Some([year, month, day]);
            Ok(())
        })
    }
}

/// Adds a person to a variable such as `author`. Either name can be empty.
///
/// # Safety
///
/// `reference` must be a reference that was not freed, the texts must point to
/// as many bytes as their lengths say, and `error` must be null or valid for
/// writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_add_name(
    reference: *mut cpx_reference,
    variable: *const c_char,
    variable_length: usize,
    family: *const c_char,
    family_length: usize,
    given: *const c_char,
    given_length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let name = Name {
                family: text(family, family_length)?.to_owned(),
                given: text(given, given_length)?.to_owned(),
                ..Name::default()
            };
            handle_mut(reference)?.add_name(text(variable, variable_length)?, name);
            Ok(())
        })
    }
}

/// Adds an institution, or a person whose name must stay as it is, to a variable
/// such as `author`.
///
/// # Safety
///
/// As for `cpx_reference_add_name`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_add_literal_name(
    reference: *mut cpx_reference,
    variable: *const c_char,
    variable_length: usize,
    name: *const c_char,
    name_length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let name = Name {
                literal: text(name, name_length)?.to_owned(),
                ..Name::default()
            };
            handle_mut(reference)?.add_name(text(variable, variable_length)?, name);
            Ok(())
        })
    }
}

/// Sets a further part, which is a `CPX_NAME_...`, of the name that was added
/// last.
///
/// # Safety
///
/// `reference` must be a reference that was not freed, `value` must point to
/// `length` bytes, and `error` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_set_name_part(
    reference: *mut cpx_reference,
    part: i32,
    value: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let name = handle_mut(reference)?.last_name();
            let name = name.ok_or_else(|| Failure::argument("no name was added"))?;
            let place = match part {
                CPX_NAME_DROPPING_PARTICLE => &mut name.dropping_particle,
                CPX_NAME_NON_DROPPING_PARTICLE => &mut name.non_dropping_particle,
                CPX_NAME_SUFFIX => &mut name.suffix,
                _ => return Err(Failure::argument(format!("a name has no part {part}"))),
            };
            *place = text(value, length)?.to_owned();
            Ok(())
        })
    }
}

/// Frees a reference. Lists to which it was added do not need it any more. Null
/// is ignored.
///
/// # Safety
///
/// `reference` must be null or a reference that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_reference_free(reference: *mut cpx_reference) {
    // SAFETY: the caller guarantees it.
    unsafe { free(reference) };
}

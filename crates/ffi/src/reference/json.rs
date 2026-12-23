//! Writes a reference as CSL-JSON.

use std::fmt::Write;

pub enum Value {
    Text(String),
    Date(Date),
    Names(Vec<Name>),
}

/// Year, month and day.
pub struct Date {
    pub start: [i32; 3],
    pub end: Option<[i32; 3]>,
}

#[derive(Default)]
pub struct Name {
    pub family: String,
    pub given: String,
    pub dropping_particle: String,
    pub non_dropping_particle: String,
    pub suffix: String,
    pub literal: String,
}

pub fn write(id: &str, item_type: &str, fields: &[(String, Value)]) -> String {
    let mut out = String::from("{\"id\":");
    string(&mut out, id);
    out.push_str(",\"type\":");
    string(&mut out, item_type);
    for (variable, value) in fields {
        // They would replace what the reference was started with.
        if matches!(variable.as_str(), "id" | "type") {
            continue;
        }
        out.push(',');
        string(&mut out, variable);
        out.push(':');
        match value {
            Value::Text(text) => string(&mut out, text),
            Value::Date(date) => {
                out.push_str("{\"date-parts\":[");
                parts(&mut out, date.start);
                if let Some(end) = date.end {
                    out.push(',');
                    parts(&mut out, end);
                }
                out.push_str("]}");
            }
            Value::Names(names) => {
                for (index, one) in names.iter().enumerate() {
                    out.push(if index == 0 { '[' } else { ',' });
                    name(&mut out, one);
                }
                out.push(']');
            }
        }
    }
    out.push('}');
    out
}

fn parts(out: &mut String, [year, month, day]: [i32; 3]) {
    // Writing to a string cannot fail.
    _ = write!(out, "[{year},{month},{day}]");
}

fn name(out: &mut String, name: &Name) {
    let parts = [
        ("family", &name.family),
        ("given", &name.given),
        ("dropping-particle", &name.dropping_particle),
        ("non-dropping-particle", &name.non_dropping_particle),
        ("suffix", &name.suffix),
        ("literal", &name.literal),
    ];
    let mut before = '{';
    for (key, text) in parts {
        if !text.is_empty() {
            out.push(before);
            string(out, key);
            out.push(':');
            string(out, text);
            before = ',';
        }
    }
    out.push_str(if before == '{' { "{}" } else { "}" });
}

fn string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\0'..'\u{20}' => _ = write!(out, "\\u{:04x}", u32::from(c)),
            _ => out.push(c),
        }
    }
    out.push('"');
}

//! The cases in `bindings/cases`, which the packages for all languages run.
//! The processor itself writes down what they expect.

use std::path::{Path, PathBuf};

use citeprocx::{
    Abbreviations, Authors, Block, Changes, Citation, Cite, Document, Error, ErrorKind, Limits,
    Locale, Multilingual, OutputFormat, Reference, Rendered, Run, Script, Slant, Style, StyleFile,
    Version, Versions, Weight, runs,
};
use serde_json::{Map, Value, json};

type Result<T> = std::result::Result<T, String>;

/// Runs all cases. If the answers differ from the files, this is an error, or
/// they are written down with `update`.
pub fn run(root: &Path, update: bool) -> Result<()> {
    let dir = root.join("bindings/cases");
    let list = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<PathBuf> = list.flatten().map(|entry| entry.path()).collect();
    files.retain(|path| path.extension().is_some_and(|e| e == "json"));
    files.sort();
    let mut different = Vec::new();
    for path in &files {
        let old = read(path)?;
        let case = serde_json::from_str(&old).map_err(|e| format!("{}: {e}", path.display()))?;
        let new =
            answer(&dir.join("files"), case).map_err(|e| format!("{}: {e}", path.display()))?;
        let new = format!("{new:#}\n");
        if new != old {
            different.push(path.display().to_string());
            if update {
                std::fs::write(path, new).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
    }
    println!(
        "{} cases, {} with new answers",
        files.len(),
        different.len()
    );
    if different.is_empty() || update {
        Ok(())
    } else {
        Err(format!("not as expected: {}", different.join(", ")))
    }
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn text<'v>(value: &'v Value, key: &str) -> Result<&'v str> {
    value[key].as_str().ok_or(format!("{key} is missing"))
}

fn index(value: &Value, key: &str) -> Result<usize> {
    let number = value[key].as_u64().ok_or(format!("{key} is missing"))?;
    usize::try_from(number).map_err(|e| e.to_string())
}

fn texts(value: &Value) -> impl Iterator<Item = &str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn limits(value: &Value) -> Result<Limits> {
    let mut limits = Limits::default();
    for (key, value) in value.as_object().into_iter().flatten() {
        let place = match key.as_str() {
            "output_bytes" => &mut limits.output_bytes,
            "render_steps" => &mut limits.render_steps,
            _ => return Err(format!("no case has used the limit {key} so far")),
        };
        *place = value.as_u64().unwrap_or_default() as usize;
    }
    Ok(limits)
}

fn format(name: &str) -> Result<OutputFormat> {
    Ok(match name {
        "html" => OutputFormat::Html,
        "plain" => OutputFormat::Plain,
        "latex" => OutputFormat::Latex,
        "typst" => OutputFormat::Typst,
        "rtf" => OutputFormat::Rtf,
        "markdown" => OutputFormat::Markdown,
        "restructuredtext" => OutputFormat::ReStructuredText,
        "runs" => OutputFormat::Runs,
        _ => return Err(format!("there is no format {name}")),
    })
}

fn versions(value: &Value) -> Versions {
    let affixes = |key: &str| {
        let mut both = texts(&value[key]).map(str::to_owned);
        Some([both.next()?, both.next()?])
    };
    Versions {
        main: match value["main"].as_str() {
            Some("transliteration") => Version::Transliteration,
            Some("translation") => Version::Translation,
            _ => Version::Original,
        },
        original: affixes("original"),
        transliteration: affixes("transliteration"),
        translation: affixes("translation"),
    }
}

fn languages(value: &Value) -> Multilingual {
    let list = |key: &str| texts(&value[key]).map(str::to_owned).collect();
    Multilingual {
        transliterations: list("transliterations"),
        translations: list("translations"),
        sorting: list("sorting"),
        persons: versions(&value["persons"]),
        institutions: versions(&value["institutions"]),
        titles: versions(&value["titles"]),
        journals: versions(&value["journals"]),
        publishers: versions(&value["publishers"]),
        places: versions(&value["places"]),
    }
}

fn citation(value: &Value) -> Result<Citation> {
    let cites = value["cites"].as_array().into_iter().flatten();
    let cites = cites.map(|cite| {
        let mut new = Cite::new(text(cite, "id")?);
        let part = |key: &str| cite[key].as_str().unwrap_or_default().to_owned();
        new.locator = part("locator");
        new.label = part("label");
        new.prefix = part("prefix");
        new.suffix = part("suffix");
        new.authors = match cite["authors"].as_str() {
            Some("hidden") => Authors::Hidden,
            Some("only") => Authors::Only,
            _ => Authors::Shown,
        };
        Ok(new)
    });
    Ok(Citation {
        cites: cites.collect::<Result<_>>()?,
        note: value["note"].as_u64().unwrap_or_default() as u32,
    })
}

fn kind(error: &Error) -> &'static str {
    match error.kind() {
        ErrorKind::Syntax => "syntax",
        ErrorKind::Limit => "limit",
        _ => "invalid",
    }
}

fn look(run: &Run<'_>) -> Vec<&'static str> {
    let looks = [
        (run.slant == Slant::Italic, "italic"),
        (run.slant == Slant::Oblique, "oblique"),
        (run.weight == Weight::Bold, "bold"),
        (run.weight == Weight::Light, "light"),
        (run.small_caps, "small_caps"),
        (run.underline, "underline"),
        (run.script == Script::Super, "superscript"),
        (run.script == Script::Sub, "subscript"),
        (run.starts_block, "starts_part"),
        (run.block == Some(Block::Paragraph), "paragraph"),
        (run.block == Some(Block::LeftMargin), "left_margin"),
        (run.block == Some(Block::RightInline), "right_inline"),
        (run.block == Some(Block::Indent), "indent"),
    ];
    let set = looks.into_iter().filter(|(is_set, _)| *is_set);
    set.map(|(_, name)| name).collect()
}

/// What a case can load by name.
struct Files<'a> {
    dir: &'a Path,
    limits: Limits,
}

impl Files<'_> {
    fn read(&self, name: &str) -> Result<String> {
        read(&self.dir.join(name))
    }

    fn style(&self, case: &Value, references: &[Reference]) -> Result<Style> {
        let xml = self.read(text(case, "style")?)?;
        let style = StyleFile::parse(xml.as_bytes(), &self.limits).map_err(|e| e.to_string())?;
        let StyleFile::Independent(mut style) = style else {
            return Err("the style only names its parent".to_owned());
        };
        for name in style.modules(case["lang"].as_str(), references) {
            if let Some(file) = case["modules"][&name].as_str() {
                let xml = self.read(file)?;
                let added = style.add_module(&name, xml.as_bytes(), &self.limits);
                added.map_err(|e| e.to_string())?;
            }
        }
        Ok(*style)
    }

    fn locales(&self, case: &Value) -> Result<Vec<Locale>> {
        let parse = |name| {
            let xml = self.read(name)?;
            Locale::parse(xml.as_bytes(), &self.limits).map_err(|e| e.to_string())
        };
        texts(&case["locales"]).map(parse).collect()
    }
}

/// Runs a case and adds the answers to it.
fn answer(dir: &Path, mut case: Value) -> Result<Value> {
    let files = Files {
        dir,
        limits: limits(&case["limits"])?,
    };
    let parse = |json: &str| {
        Reference::parse_all(json.as_bytes(), &files.limits).map_err(|e| e.to_string())
    };
    let references = parse(&files.read(text(&case, "references")?)?)?;
    let style = files.style(&case, &references)?;
    // All styles must live as long as the document.
    let mut steps: Vec<Value> = case["steps"].as_array().cloned().unwrap_or_default();
    let loaded = steps.iter().map(|step| match step["do"].as_str() {
        Some("set_style") => Ok(Some((
            files.style(step, &references)?,
            files.locales(step)?,
        ))),
        _ => Ok(None),
    });
    let loaded: Vec<Option<(Style, Vec<Locale>)>> = loaded.collect::<Result<_>>()?;

    let locales = files.locales(&case)?;
    let locales: Vec<&Locale> = locales.iter().collect();
    let output = format(case["format"].as_str().unwrap_or("html"))?;
    let lang = case["lang"].as_str();
    let mut document = Document::new(&style, lang, &locales, output, files.limits.clone());
    document.set_links(case["links"] == true);
    document.add_references(references.iter().cloned());
    if !case["languages"].is_null() {
        document.set_multilingual(languages(&case["languages"]));
    }
    if !case["abbreviations"].is_null() {
        let json = case["abbreviations"].to_string();
        let lists = Abbreviations::parse(json.as_bytes(), &files.limits);
        document.set_abbreviations(lists.map_err(|e| e.to_string())?);
    }
    for (step, loaded) in steps.iter_mut().zip(&loaded) {
        let outcome = act(&mut document, step, loaded.as_ref(), &parse)?;
        let expected = outcome.unwrap_or_else(|e| Some(json!({ "error": kind(&e) })));
        let step = step.as_object_mut().ok_or("a step is no object")?;
        set(step, "expect", expected);
    }

    let count = document.citation_count();
    let citations: Vec<&str> = (0..count).filter_map(|i| document.citation(i)).collect();
    let entries = document.bibliography();
    let entries: Vec<Value> = entries.map(|e| json!([e.id, e.text, e.label])).collect();
    let taken_apart = (case["format"] == "runs").then(|| {
        let entries = document.bibliography().map(|entry| entry.text);
        let all = citations.iter().copied().chain(entries);
        let apart = |r: Run<'_>| json!([r.text, look(&r), r.link.unwrap_or_default()]);
        all.map(|text| runs(text).map(apart).collect())
            .collect::<Vec<Value>>()
            .into()
    });
    let (citations, entries) = (json!(citations), json!(entries));
    let case_object = case.as_object_mut().ok_or("the case is no object")?;
    set(case_object, "steps", Some(steps.into()));
    set(case_object, "citations", Some(citations));
    set(case_object, "bibliography", Some(entries));
    set(case_object, "runs", taken_apart);
    Ok(case)
}

fn set(object: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    match value {
        Some(value) => object.insert(key.to_owned(), value),
        None => object.shift_remove(key),
    };
}

/// Does one step. Returns what it shows, or the error of the processor.
fn act<'a>(
    document: &mut Document<'a>,
    step: &Value,
    loaded: Option<&'a (Style, Vec<Locale>)>,
    parse: &impl Fn(&str) -> Result<Vec<Reference>>,
) -> Result<std::result::Result<Option<Value>, Error>> {
    let at = |key| index(step, key);
    let cited = || citation(&step["citation"]);
    let done = match text(step, "do")? {
        "add_references" => {
            document.add_references(parse(&step["references"].to_string())?);
            Ok(())
        }
        "remove_reference" => document.remove_reference(text(step, "id")?),
        "set_uncited" => document.set_uncited(texts(&step["ids"])),
        "append" => document.push_citation(cited()?),
        "insert" => document.insert_citation(at("index")?, cited()?),
        "replace" => document.replace_citation(at("index")?, cited()?),
        "remove" => document.remove_citation(at("index")?).map(|_| ()),
        "move" => document.move_citation(at("from")?, at("to")?),
        "set_note" => document.set_note(at("index")?, at("note")? as u32),
        "set_style" => {
            let (style, locales) = loaded.ok_or("the style was not loaded")?;
            let locales: Vec<&Locale> = locales.iter().collect();
            document.set_style(style, step["lang"].as_str(), &locales);
            Ok(())
        }
        "render" => {
            let rendered = document.render_citation(&cited()?);
            return Ok(rendered.map(|text| Some(json!({ "text": text }))));
        }
        "render_each" => {
            let rendered = document.render_each(parse(&step["references"].to_string())?);
            let texts = |all: Vec<std::result::Result<Rendered, Error>>| {
                let all = all.into_iter().map(|each| match each {
                    Ok(r) => json!([r.citation, r.text, r.label]),
                    Err(error) => json!({ "error": kind(&error) }),
                });
                json!({ "each": all.collect::<Vec<_>>() })
            };
            return Ok(rendered.map(|all| Some(texts(all))));
        }
        "update" => {
            return Ok(document
                .update()
                .map(|changes| Some(changed(document, &changes))));
        }
        other => return Err(format!("there is no step {other}")),
    };
    Ok(done.map(|()| None))
}

/// The new texts with their positions.
fn changed(document: &Document<'_>, changes: &Changes) -> Value {
    let citations = changes.citations.iter();
    let citations = citations.map(|&i| json!([i, document.citation(i)]));
    let entries = document.bibliography().enumerate();
    let entries = entries.filter(|(i, _)| changes.entries.contains(i));
    json!({
        "citations": citations.collect::<Vec<_>>(),
        "entries": entries.map(|(i, e)| json!([i, e.text])).collect::<Vec<_>>(),
        "order": changes.order,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_as_expected() {
        run(&Path::new(env!("CARGO_MANIFEST_DIR")).join(".."), false).unwrap();
    }
}

//! Compares the speed and memory of all engines in one table.

use std::process::Command;

use crate::engine::{self, Paths};
use crate::{Work, measure, run};

/// An author-date style, a style with long notes and a numeric one. The first
/// decides the rank, because not all engines can render the others.
const STYLES: [(&str, &str); 3] = [
    ("apa", "APA"),
    ("chicago-notes-bibliography", "Chicago notes"),
    ("ieee", "IEEE"),
];

struct Row {
    name: String,
    language: String,
    version: String,
    /// Milliseconds for each style, and the reason if there is none.
    times: Vec<Result<f64, String>>,
    /// The largest peak of all styles in MB.
    memory: f64,
}

impl Row {
    fn key(&self) -> f64 {
        let first = self.times.first().and_then(|time| time.as_ref().ok());
        first.copied().unwrap_or(f64::INFINITY)
    }
}

/// Installs the engines for other languages, all at the same time. Every
/// `prepare.sh` gets the directory that belongs to its engine.
pub fn prepare(paths: &Paths) -> Result<(), String> {
    let registry = engine::registry(paths)?;
    let engines = registry.as_object().ok_or("engines.json: not an object")?;
    std::thread::scope(|scope| {
        let handles: Vec<_> = engines
            .iter()
            .filter(|(_, engine)| engine["prepare"] == true)
            .map(|(name, _)| {
                scope.spawn(move || -> Result<(), String> {
                    let out = paths.engines.join(name);
                    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
                    let sources = paths.root.join("conformance/engines").join(name);
                    run(Command::new("sh")
                        .arg("prepare.sh")
                        .arg(out)
                        .current_dir(sources))
                })
            })
            .collect();
        // All of them run to the end, even if one fails.
        let results: Vec<_> = handles.into_iter().map(|h| h.join()).collect();
        results
            .into_iter()
            .try_for_each(|r| r.expect("installation thread"))
    })
}

/// Measures one engine after the other, as they would disturb each other.
pub fn print(paths: &Paths, count: usize) -> Result<(), String> {
    let registry = engine::registry(paths)?;
    let engines = registry.as_object().ok_or("engines.json: not an object")?;
    let mut rows = Vec::new();
    for (name, about) in engines {
        let text = |key: &str| about[key].as_str().unwrap_or_default().to_owned();
        let mut row = Row {
            name: name.clone(),
            language: text("language"),
            version: text("version"),
            times: Vec::new(),
            memory: 0.0,
        };
        for (style, _) in STYLES {
            let measured = measure(paths, name, style, count, Work::Document)?;
            eprintln!("{name} {style}: {measured:?}");
            row.times.push(measured.map(|measured| {
                row.memory = row.memory.max(measured.peak_mb);
                measured.fastest_ms
            }));
        }
        rows.push(row);
    }
    rows.sort_by(|a, b| a.key().total_cmp(&b.key()));
    println!("{}", table(&rows));
    Ok(())
}

/// A Markdown table with the best value of each column in bold.
fn table(rows: &[Row]) -> String {
    let least = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
    let cell = |value: f64, best: f64, unit: &str| {
        // Two digits are more than the accuracy of the measurement.
        let digits = usize::from(value < 10.0);
        let text = format!("{value:.digits$} {unit}");
        if value <= best {
            format!("**{text}**")
        } else {
            text
        }
    };
    let mut table = String::from("| Rank | Engine | Language | Version |");
    for (_, title) in STYLES {
        table += &format!(" {title} |");
    }
    table += " Peak memory |\n|---:|---|---|---|";
    table += &"---:|".repeat(STYLES.len() + 1);
    let best_memory = least(&mut rows.iter().filter(|r| r.memory > 0.0).map(|r| r.memory));
    for (index, row) in rows.iter().enumerate() {
        let is_ranked = row.key().is_finite();
        let rank = if is_ranked {
            (index + 1).to_string()
        } else {
            "–".to_owned()
        };
        let name = match row.name.as_str() {
            "citeprocx" => "**citeprocx**",
            name => name,
        };
        table += &format!("\n| {rank} | {name} | {} | {} |", row.language, row.version);
        for (column, time) in row.times.iter().enumerate() {
            let mut times = rows.iter().filter_map(|r| r.times[column].as_ref().ok());
            let best = least(&mut times.by_ref().copied());
            table += &match time {
                Ok(time) => format!(" {} |", cell(*time, best, "ms")),
                Err(_) => " fails |".to_owned(),
            };
        }
        table += &if row.memory > 0.0 {
            format!(" {} |", cell(row.memory, best_memory, "MB"))
        } else {
            " – |".to_owned()
        };
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, times: [Result<f64, String>; 3], memory: f64) -> Row {
        Row {
            name: name.to_owned(),
            language: "L".to_owned(),
            version: "1".to_owned(),
            times: times.to_vec(),
            memory,
        }
    }

    #[test]
    fn marks_the_best_values() {
        let rows = [
            row("citeprocx", [Ok(9.96), Ok(20.0), Ok(5.0)], 18.0),
            row("other", [Ok(100.0), Ok(15.0), Ok(50.0)], 12.0),
            row("third", [Err("no".to_owned()), Ok(300.0), Ok(50.0)], 30.0),
        ];
        let table = table(&rows);
        let lines: Vec<&str> = table.lines().skip(2).collect();
        assert_eq!(
            lines,
            [
                "| 1 | **citeprocx** | L | 1 | **10.0 ms** | 20 ms | **5.0 ms** | 18 MB |",
                "| 2 | other | L | 1 | 100 ms | **15 ms** | 50 ms | **12 MB** |",
                "| – | third | L | 1 | fails | 300 ms | 50 ms | 30 MB |",
            ]
        );
    }
}

//! Compares the speed, memory and conformance of all engines in one table.

use std::process::Command;

use crate::engine::{self, Paths};
use crate::{Suite, Work, measure, rating, run};

/// An author-date style, a style with long notes and a numeric one. The first
/// decides the rank, because not all engines can render the others.
const STYLES: [(&str, &str); 3] = [
    ("apa", "APA"),
    ("chicago-notes-bibliography", "Chicago notes"),
    ("ieee", "IEEE"),
];

const SUITES: [(Suite, &str); 2] = [
    (Suite::Official, "Test suite"),
    (Suite::CslM, "CSL-M tests"),
];

struct Row {
    name: String,
    url: String,
    language: String,
    version: String,
    /// The number of passed tests and of all tests in each suite.
    passed: [(usize, usize); 2],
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
        let mut passed = [(0, 0); 2];
        for (passed, (suite, _)) in passed.iter_mut().zip(SUITES) {
            *passed = rating(paths, suite, name)?;
        }
        eprintln!("{name}: {passed:?}");
        let mut row = Row {
            name: name.clone(),
            url: text("url"),
            language: text("language"),
            version: text("version"),
            passed,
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
    let suites = SUITES.iter().map(|(_, title)| title);
    for title in suites.chain(STYLES.iter().map(|(_, title)| title)) {
        table += &format!(" {title} |");
    }
    table += " Peak memory |\n|---:|---|---|---|";
    table += &"---:|".repeat(SUITES.len() + STYLES.len() + 1);
    let best_memory = least(&mut rows.iter().filter(|r| r.memory > 0.0).map(|r| r.memory));
    for (index, row) in rows.iter().enumerate() {
        let is_ranked = row.key().is_finite();
        let rank = if is_ranked {
            (index + 1).to_string()
        } else {
            "–".to_owned()
        };
        let name = match row.name.as_str() {
            "citeprocx" => "**citeprocx**".to_owned(),
            name => format!("[{name}]({})", row.url),
        };
        table += &format!("\n| {rank} | {name} | {} | {} |", row.language, row.version);
        for (column, (passed, all)) in row.passed.into_iter().enumerate() {
            // Rounded down, so that only an engine without failures gets 100%.
            let share = (passed * 1000).checked_div(all).unwrap_or(0);
            let share = format!("{passed} ({}.{}%)", share / 10, share % 10);
            let most = rows.iter().map(|r| r.passed[column].0).max();
            table += &if Some(passed) == most {
                format!(" **{share}** |")
            } else {
                format!(" {share} |")
            };
        }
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

    fn row(name: &str, passed: [usize; 2], times: [Result<f64, String>; 3], memory: f64) -> Row {
        Row {
            name: name.to_owned(),
            url: format!("https://{name}.example"),
            language: "L".to_owned(),
            version: "1".to_owned(),
            passed: [(passed[0], 800), (passed[1], 300)],
            times: times.to_vec(),
            memory,
        }
    }

    #[test]
    fn marks_the_best_values() {
        let rows = [
            row("citeprocx", [700, 270], [Ok(9.96), Ok(20.0), Ok(5.0)], 18.0),
            row("other", [799, 30], [Ok(100.0), Ok(15.0), Ok(50.0)], 12.0),
            row(
                "third",
                [0, 0],
                [Err("no".to_owned()), Ok(300.0), Ok(50.0)],
                30.0,
            ),
        ];
        let table = table(&rows);
        let lines: Vec<&str> = table.lines().skip(2).collect();
        assert_eq!(
            lines,
            [
                "| 1 | **citeprocx** | L | 1 | 700 (87.5%) | **270 (90.0%)** | **10.0 ms** | 20 ms | **5.0 ms** | 18 MB |",
                "| 2 | [other](https://other.example) | L | 1 | **799 (99.8%)** | 30 (10.0%) | 100 ms | **15 ms** | 50 ms | **12 MB** |",
                "| – | [third](https://third.example) | L | 1 | 0 (0.0%) | 0 (0.0%) | fails | 300 ms | 50 ms | 30 MB |",
            ]
        );
    }
}

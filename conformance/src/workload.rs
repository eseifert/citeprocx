//! Inputs for speed measurements. The same seed always gives the same input.

use serde_json::{Value, json};

const FAMILY: [&str; 12] = [
    "Smith", "Miller", "Garcia", "Chen", "Kim", "Nguyen", "Okafor", "Müller", "Rossi", "Silva",
    "Tanaka", "Ivanov",
];
const GIVEN: [&str; 8] = [
    "Anna", "Alan", "Bea", "Boris", "Carla", "Chen", "David", "Dora",
];

/// References with few distinct names and years, so that many are ambiguous.
pub fn items(count: usize) -> Vec<Value> {
    let mut state: u32 = 12345;
    let mut next = move |n: usize| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
        // The low bits of this generator repeat quickly.
        (state >> 8) as usize % n
    };
    (0..count)
        .map(|i| {
            let authors: Vec<Value> = (0..1 + next(5))
                .map(|_| {
                    let initial = char::from(b'A' + next(8) as u8);
                    json!({
                        "family": FAMILY[next(12)],
                        "given": format!("{} {initial}.", GIVEN[next(8)]),
                    })
                })
                .collect();
            json!({
                "id": format!("i{i}"),
                "type": "article-journal",
                "title": format!("A study of topic {} in context {i}", next(500)),
                "container-title": format!("Journal of Things {}", next(40)),
                "volume": (1 + next(60)).to_string(),
                "issue": (1 + next(12)).to_string(),
                "page": format!("{}-{}", 100 + next(300), 420 + next(99)),
                "DOI": format!("10.1000/x{i}"),
                "author": authors,
                "issued": { "date-parts": [[2000 + next(20)]] },
            })
        })
        .collect()
}

/// A document that cites every item once.
pub fn citations(items: &[Value]) -> Vec<Value> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            json!({
                "citationID": format!("c{i}"),
                "citationItems": [{ "id": item["id"] }],
                "properties": { "noteIndex": i + 1 },
            })
        })
        .collect()
}

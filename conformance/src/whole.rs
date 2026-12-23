//! Turns fixtures into jobs for engines that only render whole documents.

use serde_json::{Map, Value, json};

/// The document that the editing steps of a fixture end with. Other jobs only
/// get a common form: every value of a cite and every `id` is a text, because
/// some engines distinguish `1` from `"1"`.
pub fn job(job: &Value) -> Value {
    let mut job = job.clone();
    if job["work"] == "steps" {
        job["citations"] = document(&job["citations"]);
        job["work"] = json!("document");
    }
    let is_document = job["work"] == "document";
    for citation in job["citations"].as_array_mut().into_iter().flatten() {
        let cites = match is_document {
            true => &mut citation["citationItems"],
            false => citation,
        };
        for cite in cites.as_array_mut().into_iter().flatten() {
            for value in cite.as_object_mut().into_iter().flat_map(Map::values_mut) {
                write_number(value);
            }
        }
    }
    let items = job["items"].as_array_mut();
    for item in items.into_iter().flatten() {
        write_number(&mut item["id"]);
    }
    if is_document {
        // Not all engines leave out references that are not cited.
        let cited: Vec<Value> = job["citations"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|citation| citation["citationItems"].as_array().into_iter().flatten())
            .map(|cite| cite["id"].clone())
            .collect();
        if let Some(items) = job["items"].as_array_mut() {
            items.retain(|item| cited.contains(&item["id"]));
        }
    }
    job
}

fn write_number(value: &mut Value) {
    if let Value::Number(number) = value {
        *value = Value::String(number.to_string());
    }
}

/// Each step is a citation with the ids and notes of those before and after.
fn document(steps: &Value) -> Value {
    let steps = steps.as_array().map_or(&[][..], Vec::as_slice);
    let Some(last) = steps.last() else {
        return json!([]);
    };
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let own = json!([last[0]["citationID"], last[0]["properties"]["noteIndex"]]);
    let order = list(&last[1])
        .into_iter()
        .chain([own])
        .chain(list(&last[2]));
    let citations = order.filter_map(|place| {
        let step = steps
            .iter()
            .rev()
            .find(|step| step[0]["citationID"] == place[0])?;
        Some(json!({
            "citationID": place[0],
            "citationItems": step[0]["citationItems"],
            "properties": { "noteIndex": place[1].as_u64().unwrap_or(0) },
        }))
    });
    Value::Array(citations.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_all_editing_steps() {
        let step = |id: &str, item: Value, before: Value, after: Value| {
            let citation = json!({
                "citationID": id,
                "citationItems": [{ "id": item }],
                "properties": { "noteIndex": 9 },
            });
            json!([citation, before, after])
        };
        let steps = json!({
            "work": "steps",
            "items": [{ "id": 1 }, { "id": "b" }, { "id": "unused" }],
            "citations": [
                step("x", json!(1), json!([]), json!([])),
                step("y", json!("unused"), json!([["x", 1]]), json!([])),
                step("y", json!("b"), json!([]), json!([["x", 2]])),
            ],
        });
        let done = job(&steps);
        let short = |c: &Value| {
            (
                c["citationID"].clone(),
                c["citationItems"][0]["id"].clone(),
                c["properties"]["noteIndex"].clone(),
            )
        };
        let citations: Vec<_> = done["citations"]
            .as_array()
            .unwrap()
            .iter()
            .map(short)
            .collect();
        assert_eq!(
            citations,
            [
                (json!("y"), json!("b"), json!(9)),
                (json!("x"), json!("1"), json!(2)),
            ]
        );
        assert_eq!(done["items"], json!([{ "id": "1" }, { "id": "b" }]));
    }
}

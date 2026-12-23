//! Adapter for the ABorakati fork of citeproc-rs.
//!
//! The fork is MPL-2.0. This adapter was written from its README and generated
//! API documentation only, not from its source.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use citeproc::engine::{
    CiteInput, ClusterInput, Engine as Fork, MapLocaleFetcher, OutputFormatKind,
};
use citeproc::prelude::Reference;
use conformance_adapter::{Citation, Engine, Job, Output, Value, Work, serve, text};

struct Adapter;

fn cites(items: &[Value]) -> Vec<CiteInput> {
    let string = |v: &Value| v.as_str().map(str::to_owned);
    items
        .iter()
        .map(|i| {
            let mut cite = CiteInput::new(text(&i["id"]).unwrap_or_default());
            cite.locator = text(&i["locator"]);
            cite.label = string(&i["label"]);
            cite.prefix = string(&i["prefix"]);
            cite.suffix = string(&i["suffix"]);
            cite.suppress_author = i["suppress-author"] == Value::Bool(true);
            cite.author_only = i["author-only"] == Value::Bool(true);
            cite
        })
        .collect()
}

fn cluster(c: &Citation) -> ClusterInput {
    ClusterInput::new(Some(c.id.clone()), cites(&c.items), c.note)
}

impl Engine for Adapter {
    fn render(&mut self, job: &mut Job) -> Result<Output, String> {
        let e = |e: citeproc::engine::EngineError| format!("{e:?}");
        let locales = job.locales.iter();
        let locales = locales.map(|(tag, xml)| (tag.clone(), Arc::new(xml.clone())));
        let fetcher = Arc::new(MapLocaleFetcher::from_arc_map(locales.collect()));
        let mut engine = Fork::new(&job.style, None, false, Some(fetcher)).map_err(e)?;
        engine.set_output_format(OutputFormatKind::Html);
        let items: Vec<Reference> = serde_json::from_str(&std::mem::take(&mut job.items)).map_err(|e| e.to_string())?;
        engine.update_items(items);

        let mut out = Output::default();
        let bibliography = match &job.work {
            Work::Clusters(clusters, b) => {
                for c in clusters {
                    out.citations
                        .push(engine.make_citation_cluster(cites(c)).map_err(e)?);
                }
                *b
            }
            Work::Steps(steps, b) => {
                let mut texts = HashMap::new();
                let mut last = Vec::new();
                for s in steps {
                    let result = engine
                        .process_citation_cluster(cluster(&s.citation), &s.before, &s.after)
                        .map_err(e)?;
                    last = result.updates.iter().map(|u| u.2.clone()).collect();
                    texts.extend(result.updates.into_iter().map(|(_, text, id)| (id, text)));
                }
                if let Some(s) = steps.last() {
                    let order: Vec<&String> = (s.before.iter().map(|b| &b.0))
                        .chain([&s.citation.id])
                        .chain(s.after.iter().map(|a| &a.0))
                        .collect();
                    out.citations = order
                        .iter()
                        .map(|i| texts.get(*i).cloned().unwrap_or_default())
                        .collect();
                    out.updated = Some(order.iter().map(|i| last.contains(*i)).collect());
                }
                *b
            }
            Work::Document(d) => {
                let done = engine
                    .rebuild_processor_state(d.iter().map(|c| cluster(&c)).collect(), None)
                    .map_err(e)?;
                out.citations = done.into_iter().map(|c| c.2).collect();
                true
            }
            Work::Append(d) => {
                let mut texts = HashMap::new();
                let mut before = Vec::new();
                for c in d.iter() {
                    let input = cluster(&c);
                    let start = Instant::now();
                    let result = engine
                        .process_citation_cluster(input, &before, &[])
                        .map_err(e)?;
                    out.append_us.push(start.elapsed().as_secs_f64() * 1e6);
                    before.push((c.id.clone(), c.note));
                    texts.extend(result.updates.into_iter().map(|(_, text, id)| (id, text)));
                }
                out.citations = d
                    .iter()
                    .map(|c| texts.remove(&c.id).unwrap_or_default())
                    .collect();
                true
            }
        };
        if bibliography {
            out.bibliography = engine.make_bibliography(None).map(|b| {
                format!(
                    "{}{}{}",
                    b.params.bibstart,
                    b.entries.concat(),
                    b.params.bibend
                )
            });
        }
        Ok(out)
    }
}

fn main() {
    serve(Adapter);
}

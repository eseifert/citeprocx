"""Adapter for citeproc-py. Protocol: see conformance/adapter/src/lib.rs.

It renders whole documents and single citations, but no edits.
"""

import io
import json
import sys
import time
import warnings

from citeproc import (
    Citation,
    CitationItem,
    CitationStylesBibliography,
    CitationStylesStyle,
    Locator,
    formatter,
)
from citeproc.source.json import CiteProcJSON


def cite(item):
    options = {key: item[key] for key in ("prefix", "suffix") if item.get(key)}
    if item.get("locator"):
        options["locator"] = Locator(item.get("label") or "page", item["locator"])
    return CitationItem(item["id"], **options)


def render(job):
    if job["work"] not in ("document", "clusters"):
        raise ValueError(f"unsupported: {job['work']}")
    style = CitationStylesStyle(io.BytesIO(job["style"].encode()), validate=False)
    source = CiteProcJSON(job["items"])
    document = CitationStylesBibliography(style, source, formatter.html)
    if job["work"] == "clusters":
        # All references belong to the bibliography, in the order of the data.
        document.register(Citation([CitationItem(item["id"]) for item in job["items"]]))
        clusters = job["citations"]
    else:
        clusters = [citation["citationItems"] for citation in job["citations"]]
    citations = [Citation([cite(item) for item in cluster]) for cluster in clusters]
    for citation in citations:
        document.register(citation)
    if style.has_bibliography():
        document.sort()
    texts = [str(document.cite(citation, lambda item: None)) for citation in citations]
    entries = None
    if job.get("bibliography", True) and style.has_bibliography():
        entries = "".join(
            f'  <div class="csl-entry">{entry}</div>\n' for entry in document.bibliography()
        )
        entries = f'<div class="csl-bib-body">\n{entries}</div>'
    return {"citations": texts, "bibliography": entries}


warnings.simplefilter("ignore")
for line in sys.stdin:
    try:
        job = json.loads(line)
        start = time.perf_counter()
        answer = render(job)
        answer["elapsed_us"] = (time.perf_counter() - start) * 1e6
    except Exception as error:
        answer = {"error": f"{type(error).__name__}: {error}"}
    print(json.dumps(answer), flush=True)

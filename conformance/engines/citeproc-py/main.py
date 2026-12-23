"""Adapter for citeproc-py. Protocol: see conformance/adapter/src/lib.rs.

It only renders whole documents, for the speed comparison.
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
    formatter,
)
from citeproc.source.json import CiteProcJSON


def render(job):
    if job["work"] != "document":
        raise ValueError(f"unsupported: {job['work']}")
    style = CitationStylesStyle(io.BytesIO(job["style"].encode()), validate=False)
    source = CiteProcJSON(job["items"])
    document = CitationStylesBibliography(style, source, formatter.html)
    citations = [
        Citation([CitationItem(item["id"]) for item in citation["citationItems"]])
        for citation in job["citations"]
    ]
    for citation in citations:
        document.register(citation)
    document.sort()
    texts = [str(document.cite(citation, lambda item: None)) for citation in citations]
    entries = "\n".join(str(entry) for entry in document.bibliography())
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

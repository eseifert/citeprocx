// Adapter for citeproc-go. Protocol: see conformance/adapter/src/lib.rs.
// It only renders whole documents, for the speed comparison.
package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"os"
	"time"

	"github.com/signalridge/citeproc-go"
)

type job struct {
	Work      string
	Style     string
	Items     json.RawMessage
	Citations []struct {
		CitationID    string
		CitationItems []struct{ ID string }
		Properties    struct{ NoteIndex int }
	}
}

type answer struct {
	Citations    []string `json:"citations,omitempty"`
	Bibliography string   `json:"bibliography,omitempty"`
	Elapsed      float64  `json:"elapsed_us,omitempty"`
	Error        string   `json:"error,omitempty"`
}

func render(job job, locale *citeproc.Locale) (out answer, err error) {
	defer func() {
		if problem := recover(); problem != nil {
			err = fmt.Errorf("panic: %v", problem)
		}
	}()
	if job.Work != "document" {
		return out, fmt.Errorf("unsupported: %s", job.Work)
	}
	style, err := citeproc.ParseStyle([]byte(job.Style))
	if err != nil {
		return out, err
	}
	items, err := citeproc.ParseItems(job.Items)
	if err != nil {
		return out, err
	}
	processor := citeproc.NewProcessor(style, citeproc.WithLocales(locale))
	processor.AddItems(items...)
	clusters := make([]citeproc.Cluster, 0, len(job.Citations))
	for _, citation := range job.Citations {
		cluster := citeproc.Cluster{ID: citation.CitationID, NoteIndex: citation.Properties.NoteIndex}
		for _, item := range citation.CitationItems {
			cluster.Items = append(cluster.Items, citeproc.CiteItem{ID: item.ID})
		}
		clusters = append(clusters, cluster)
	}
	update, err := processor.SetClusters(clusters)
	if err != nil {
		return out, err
	}
	texts, err := processor.CitationClusters()
	if err != nil {
		return out, err
	}
	for _, text := range texts {
		out.Citations = append(out.Citations, text.Rendered.HTML())
	}
	if update.Bibliography != nil {
		out.Bibliography = update.Bibliography.HTML()
	} else if bibliography, err := processor.Bibliography(); err == nil {
		out.Bibliography = bibliography.HTML()
	}
	return out, nil
}

func main() {
	xml, err := os.ReadFile(os.Args[1] + "/locales-en-US.xml")
	if err != nil {
		panic(err)
	}
	locale, err := citeproc.ParseLocale(xml)
	if err != nil {
		panic(err)
	}
	in := bufio.NewReader(os.Stdin)
	out := json.NewEncoder(os.Stdout)
	for {
		line, err := in.ReadBytes('\n')
		if err != nil {
			return
		}
		var job job
		var result answer
		if err = json.Unmarshal(line, &job); err == nil {
			start := time.Now()
			result, err = render(job, locale)
			result.Elapsed = float64(time.Since(start).Nanoseconds()) / 1000
		}
		if err != nil {
			result = answer{Error: err.Error()}
		}
		if out.Encode(result) != nil {
			return
		}
	}
}

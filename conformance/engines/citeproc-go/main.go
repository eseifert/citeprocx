// Adapter for citeproc-go. Protocol: see conformance/adapter/src/lib.rs.
// It renders whole documents and single citations, but no edits.
package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"time"

	"github.com/signalridge/citeproc-go"
)

type cite struct {
	ID             string
	Locator        string
	Label          string
	Prefix         string
	Suffix         string
	SuppressAuthor bool `json:"suppress-author"`
	AuthorOnly     bool `json:"author-only"`
}

type citation struct {
	CitationID    string
	CitationItems []cite
	Properties    struct{ NoteIndex int }
}

type job struct {
	Work         string
	Style        string
	Items        json.RawMessage
	Citations    json.RawMessage
	Bibliography *bool
}

type answer struct {
	Citations    []string `json:"citations,omitempty"`
	Bibliography string   `json:"bibliography,omitempty"`
	Elapsed      float64  `json:"elapsed_us,omitempty"`
	Error        string   `json:"error,omitempty"`
}

func cluster(cites []cite) (out citeproc.Cluster) {
	for _, cite := range cites {
		item := citeproc.CiteItem{
			ID: cite.ID, Locator: cite.Locator, Prefix: cite.Prefix, Suffix: cite.Suffix,
			SuppressAuthor: cite.SuppressAuthor, AuthorOnly: cite.AuthorOnly,
		}
		if cite.Label != "" {
			item.LocatorType = citeproc.NormalizeLocator(cite.Label)
		}
		out.Items = append(out.Items, item)
	}
	return out
}

func render(job job, locales []*citeproc.Locale) (out answer, err error) {
	defer func() {
		if problem := recover(); problem != nil {
			err = fmt.Errorf("panic: %v", problem)
		}
	}()
	style, err := citeproc.ParseStyle([]byte(job.Style))
	if err != nil {
		return out, err
	}
	items, err := citeproc.ParseItems(job.Items)
	if err != nil {
		return out, err
	}
	processor := citeproc.NewProcessor(style, citeproc.WithLocales(locales...))
	processor.AddItems(items...)
	switch job.Work {
	case "clusters":
		var all [][]cite
		if err = json.Unmarshal(job.Citations, &all); err != nil {
			return out, err
		}
		// The test harness of citeproc-go does it in the same way.
		for i, cites := range all {
			next := cluster(cites)
			next.NoteIndex = i + 1
			if _, err := processor.Cite(next); err != nil {
				return out, err
			}
		}
		texts, err := processor.Citations()
		if err != nil {
			return out, err
		}
		for _, text := range texts {
			out.Citations = append(out.Citations, text.HTML())
		}
	case "document":
		var all []citation
		if err = json.Unmarshal(job.Citations, &all); err != nil {
			return out, err
		}
		clusters := make([]citeproc.Cluster, 0, len(all))
		for _, citation := range all {
			next := cluster(citation.CitationItems)
			next.ID, next.NoteIndex = citation.CitationID, citation.Properties.NoteIndex
			clusters = append(clusters, next)
		}
		if _, err = processor.SetClusters(clusters); err != nil {
			return out, err
		}
		texts, err := processor.CitationClusters()
		if err != nil {
			return out, err
		}
		for _, text := range texts {
			out.Citations = append(out.Citations, text.Rendered.HTML())
		}
	default:
		return out, fmt.Errorf("unsupported: %s", job.Work)
	}
	if job.Bibliography == nil || *job.Bibliography {
		if bibliography, err := processor.Bibliography(); err == nil {
			out.Bibliography = bibliography.HTML()
		}
	}
	return out, nil
}

var language = regexp.MustCompile(`default-locale=["']([a-z]+)`)

// Reads American English and all files with the language of the style, once.
func locales(style string, known map[string][]*citeproc.Locale) ([]*citeproc.Locale, error) {
	key := "en"
	if match := language.FindStringSubmatch(style); match != nil {
		key = match[1]
	}
	if found, ok := known[key]; ok {
		return found, nil
	}
	paths, err := filepath.Glob(os.Args[1] + "/locales-" + key + "-*.xml")
	if err != nil {
		return nil, err
	}
	if key != "en" {
		paths = append(paths, os.Args[1]+"/locales-en-US.xml")
	}
	for _, path := range paths {
		xml, err := os.ReadFile(path)
		if err != nil {
			return nil, err
		}
		locale, err := citeproc.ParseLocale(xml)
		if err != nil {
			return nil, err
		}
		known[key] = append(known[key], locale)
	}
	return known[key], nil
}

func answerTo(line []byte, known map[string][]*citeproc.Locale) (result answer, err error) {
	var job job
	if err = json.Unmarshal(line, &job); err != nil {
		return result, err
	}
	locales, err := locales(job.Style, known)
	if err != nil {
		return result, err
	}
	start := time.Now()
	result, err = render(job, locales)
	result.Elapsed = float64(time.Since(start).Nanoseconds()) / 1000
	return result, err
}

func main() {
	in := bufio.NewReader(os.Stdin)
	out := json.NewEncoder(os.Stdout)
	known := map[string][]*citeproc.Locale{}
	for {
		line, err := in.ReadBytes('\n')
		if err != nil {
			return
		}
		result, err := answerTo(line, known)
		if err != nil {
			result = answer{Error: err.Error()}
		}
		if out.Encode(result) != nil {
			return
		}
	}
}

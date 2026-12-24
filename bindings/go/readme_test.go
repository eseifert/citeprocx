package citeprocx

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"testing"
)

// The quick start is a program of its own that uses this module.
func TestReadme(t *testing.T) {
	if testing.Short() {
		t.Skip("it builds a program")
	}
	readme := must[[]byte](t)(os.ReadFile("README.md"))
	block := regexp.MustCompile("(?s)```go\n(package main.*?)```").FindSubmatch(readme)
	directory := t.TempDir()
	write := func(name string, data []byte) {
		if err := os.WriteFile(filepath.Join(directory, name), data, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	here := must[string](t)(os.Getwd())
	write("main.go", block[1])
	write("go.mod", []byte("module example\n\ngo 1.26\n\nrequire github.com/eseifert/citeprocx/bindings/go v0.0.0\n\n"+
		"replace github.com/eseifert/citeprocx/bindings/go => "+here+"\n"))
	write("go.sum", must[[]byte](t)(os.ReadFile("go.sum")))
	write("apa.csl", file(t, "author-date.csl"))
	write("locales-en-US.xml", file(t, "locales-en-US.xml"))
	command := exec.Command("go", "run", "-mod=mod", ".")
	command.Dir = directory
	output, err := command.CombinedOutput()
	const entry = "Doe, Jane. 2020. <i>On Citations</i>.\n"
	if err != nil || string(output) != entry+"0 (Doe 2020, p. 12)\n"+entry {
		t.Errorf("%v\n%s", err, output)
	}
}

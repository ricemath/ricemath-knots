package knots

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
}

// Given marked examples, when the document is checked, then code and output match exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readDocsFile(t, "docs/go.md")
	source := readDocsFile(t, "go/example_test.go")
	marked := regexp.MustCompile(`(?ms)^// docs:start\n((?:.*?\n)??)// docs:end$`).FindAllStringSubmatch(source, -1)
	if len(marked) != 2 {
		t.Fatalf("example_test.go: got %d marked examples, want 2", len(marked))
	}
	var output strings.Builder
	for _, match := range marked {
		code := strings.TrimRight(match[1], "\n") + "\n"
		if !strings.Contains(doc, "```go\n"+code+"```\n") {
			t.Errorf("docs/go.md: missing Go block for %s", strings.SplitN(code, "\n", 2)[0])
		}
		_, lines, ok := strings.Cut(match[1], "// Output:\n")
		if !ok {
			t.Fatal("marked example has no Output block")
		}
		for _, line := range strings.Split(lines, "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "//") {
				break
			}
			output.WriteString(strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
			output.WriteByte('\n')
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, rest, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md: missing expected output block")
	}
	actual, _, closed := strings.Cut(rest, "```\n")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	wantLines := strings.Split(output.String(), "\n")
	gotLines := strings.Split(actual, "\n")
	start := strings.Count(doc[:len(doc)-len(rest)], "\n") + 1
	for i := 0; i < max(len(wantLines), len(gotLines)); i++ {
		if i >= len(wantLines) || i >= len(gotLines) {
			t.Fatalf("docs/go.md:%d: output line count differs: got %d, want %d", start+i, len(gotLines), len(wantLines))
		}
		if gotLines[i] != wantLines[i] {
			t.Errorf("docs/go.md:%d: got %q, want %q", start+i, gotLines[i], wantLines[i])
		}
	}
}

// Given the Rust-to-Go function map, when the document is checked, then all 31 names appear.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readDocsFile(t, "docs/go.md")
	source := readDocsFile(t, "go/moves_test.go")
	_, source, _ = strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(")
	names := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)`).FindAllStringSubmatch(source, -1)
	if len(names) != 31 {
		t.Fatalf("function map: got %d entries, want 31", len(names))
	}
	for _, name := range names {
		for _, symbol := range name[1:] {
			if !strings.Contains(doc, "`"+symbol+"`") {
				t.Errorf("docs/go.md: missing function %s", symbol)
			}
		}
	}
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+section+"\n") {
			t.Errorf("docs/go.md: missing section %s", section)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md: unfinished text")
	}
}

func readGoFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given go/README.md, when it is checked, then the sections are in the order of the plan.
func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readGoFile(t, "README.md")
	pos := -1
	for _, heading := range []string{
		"# knots, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	} {
		at := strings.Index(readme, "\n"+heading+"\n")
		if heading == "# knots, for Go" && strings.HasPrefix(readme, heading+"\n") {
			at = 0
		}
		if at < 0 || at <= pos {
			t.Fatalf("README.md: section %q missing or out of order", heading)
		}
		pos = at
	}
}

// Given the first marked example, when README.md is checked, then its code and output are the same.
func TestReadmeHoldsTheExample(t *testing.T) {
	readme := readGoFile(t, "README.md")
	source := readGoFile(t, "example_test.go")
	match := regexp.MustCompile(`(?ms)^// docs:start\n(.*?)\n}\n\n// docs:end$`).FindStringSubmatch(source)
	if match == nil {
		t.Fatal("example_test.go: no marked example")
	}
	_, body, _ := strings.Cut(match[1], "{\n")
	_, block, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README.md: no go block")
	}
	block, _, _ = strings.Cut(block, "```\n")
	_, block, ok = strings.Cut(block, "func main() {\n")
	if !ok {
		t.Fatal("README.md: no func main")
	}
	block = strings.TrimSuffix(strings.TrimRight(block, "\n"), "\n}")
	compareLines(t, "README.md go block", block, body)

	_, lines, ok := strings.Cut(match[1], "// Output:\n")
	if !ok {
		t.Fatal("marked example has no Output block")
	}
	var want []string
	for _, line := range strings.Split(lines, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "//") {
			break
		}
		want = append(want, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
	}
	_, text, ok := strings.Cut(readme, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	text, _, _ = strings.Cut(text, "```\n")
	compareLines(t, "README.md text block", strings.TrimRight(text, "\n"), strings.Join(want, "\n"))
}

func compareLines(t *testing.T, what, got, want string) {
	t.Helper()
	g, w := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(g), len(w)); i++ {
		if i >= len(g) || i >= len(w) {
			t.Fatalf("%s line %d: line count differs: got %d, want %d", what, i+1, len(g), len(w))
		}
		if g[i] != w[i] {
			t.Errorf("%s line %d: got %q, want %q", what, i+1, g[i], w[i])
		}
	}
}

// Given the Markdown files of go/, when links are checked, then each is relative to a file or is https.
func TestGoMarkdownLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readGoFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q is not https and not a file of go/", name, target)
			}
		}
	}
}

// Given CHANGELOG.md, when it is read, then the top version equals Version and the tag form is named.
func TestChangelogTopVersion(t *testing.T) {
	log := readGoFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(log, "go/v"+Version) {
		t.Errorf("CHANGELOG.md: missing tag go/v%s", Version)
	}
}

// Given the files of go/, when they are read, then none uses a replace line for this module.
func TestNoReplaceLines(t *testing.T) {
	bad := "github.com/ricemath/ricemath-knots-rust/go"
	replace := regexp.MustCompile(`replace\s+ricemath\.com/knots`)
	err := filepath.WalkDir(".", func(path string, d os.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" || path == "pages_test.go" || strings.HasPrefix(path, "testdata") {
			return err
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		if strings.Contains(string(data), bad) || replace.Match(data) {
			t.Errorf("%s: names a replace line or the old module path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

package knots

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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

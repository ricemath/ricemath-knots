package knots

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

type pageExample struct{ code, want string }

// pageExamples returns each Go block of README.md that a text block follows at once.
func pageExamples(t *testing.T) []pageExample {
	t.Helper()
	readme := readGoFile(t, "README.md")
	matches := regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```").FindAllStringSubmatch(readme, -1)
	found := make([]pageExample, 0, len(matches))
	for _, m := range matches {
		found = append(found, pageExample{m[1], strings.TrimRight(m[2], "\n")})
	}
	return found
}

// runGo runs one main package that imports this module and returns its output.
func runGo(t *testing.T, source string) string {
	t.Helper()
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	module := fmt.Sprintf("module ex\n\ngo 1.24\n\nrequire ricemath.com/knots v0.0.0\n\nreplace ricemath.com/knots => %s\n", here)
	for name, text := range map[string]string{"go.mod": module, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOTOOLCHAIN=local", "GOPROXY=off", "GOWORK=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return string(out)
}

// Given the examples of go/README.md, when each is run, then its output equals the text block after it.
func TestReadmeExamplesRunAndMatch(t *testing.T) {
	const header = "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math/big\"\n\n\tknots \"ricemath.com/knots\"\n)\n\nvar _ = errors.Is\nvar _ = big.NewInt\n\n"
	var body, main strings.Builder
	var want []string
	programs, snippets := 0, 0
	for _, ex := range pageExamples(t) {
		if strings.HasPrefix(ex.code, "package main") {
			programs++
			if got := strings.TrimRight(runGo(t, ex.code), "\n"); got != ex.want {
				t.Errorf("program %d: got %q, want %q", programs, got, ex.want)
			}
			continue
		}
		snippets++
		fmt.Fprintf(&body, "func ex%d() {\n%s}\n\n", snippets, ex.code)
		fmt.Fprintf(&main, "\tfmt.Println(\"@@\")\n\tex%d()\n", snippets)
		want = append(want, ex.want)
	}
	if programs < 2 || snippets < 31 {
		t.Fatalf("README.md: %d programs and %d snippets, want at least 2 and 31", programs, snippets)
	}
	out := runGo(t, header+body.String()+"func main() {\n"+main.String()+"}\n")
	parts := strings.Split(out, "@@\n")[1:]
	if len(parts) != len(want) {
		t.Fatalf("got %d outputs, want %d", len(parts), len(want))
	}
	for i, part := range parts {
		if got := strings.TrimRight(part, "\n"); got != want[i] {
			t.Errorf("example %d: got %q, want %q", i+1, got, want[i])
		}
	}
}

// Given go/README.md, when the headings are read, then each function has its own section with every field.
func TestReadmeEveryFunctionHasASection(t *testing.T) {
	readme := readGoFile(t, "README.md")
	source := readGoFile(t, "moves_test.go")
	_, source, _ = strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(")
	names := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)`).FindAllStringSubmatch(source, -1)
	if len(names) != 31 {
		t.Fatalf("function map: got %d entries, want 31", len(names))
	}
	_, sections, _ := strings.Cut(readme, "\n## Functions\n")
	sections, _, _ = strings.Cut(sections, "\n## Errors\n")
	for _, name := range names {
		_, rest, ok := strings.Cut(sections, "\n### `"+name[2]+"`\n")
		if !ok {
			t.Errorf("README.md: no section for %s", name[2])
			continue
		}
		rest, _, _ = strings.Cut(rest, "\n### ")
		for _, field := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(rest, "\n"+field) && !strings.HasPrefix(rest, "\n"+field) {
				t.Errorf("README.md: section %s has no %s", name[2], field)
			}
		}
	}
}

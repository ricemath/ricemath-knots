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

// pageExample is one Go block of README.md and the text block after it.
type pageExample struct {
	code, want string
}

var pageBlocks = regexp.MustCompile("(?s)```go\n((?:[^`]|`[^`]|``[^`])*)```\n\n```text\n((?:[^`]|`[^`]|``[^`])*)```\n")

func trimLines(s string) string {
	lines := strings.Split(strings.TrimRight(s, "\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimRight(line, " \t")
	}
	return strings.Join(lines, "\n")
}

// runGoProgram runs source as package main in a temporary module that uses this checkout.
func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	mod := fmt.Sprintf("module ex\n\ngo 1.24\n\nrequire ricemath.com/knots v0.0.0\n\nreplace ricemath.com/knots => %s\n", here)
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local", "CGO_ENABLED=0")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return string(out)
}

// Given the examples of go/README.md, when each one runs, then its printed output equals the text block after it.
func TestReadmeExamplesPrintTheirOutput(t *testing.T) {
	readme := readGoFile(t, "README.md")
	found := pageBlocks.FindAllStringSubmatch(readme, -1)
	if len(found) < 33 {
		t.Fatalf("README.md: got %d example blocks, want at least 33 (2 quick start and 31 functions)", len(found))
	}
	var snippets []pageExample
	for _, match := range found {
		example := pageExample{code: match[1], want: match[2]}
		if strings.Contains(example.code, "package main") {
			if got := runGoProgram(t, example.code); trimLines(got) != trimLines(example.want) {
				t.Errorf("README.md program:\n%s\ngot:\n%s\nwant:\n%s", example.code, got, example.want)
			}
			continue
		}
		snippets = append(snippets, example)
	}
	if len(snippets) != 31 {
		t.Fatalf("README.md: got %d function examples, want 31", len(snippets))
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tknots \"ricemath.com/knots\"\n)\n\nvar _ = errors.New\n\n")
	for i, example := range snippets {
		fmt.Fprintf(&program, "func ex%d() {\n%s\n}\n\n", i, example.code)
	}
	program.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&program, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	program.WriteString("}\n")
	parts := strings.Split(runGoProgram(t, program.String()), "=== ")[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("got %d outputs, want %d", len(parts), len(snippets))
	}
	for i, part := range parts {
		_, got, _ := strings.Cut(part, "\n")
		if trimLines(got) != trimLines(snippets[i].want) {
			t.Errorf("example %d:\n%s\ngot:\n%s\nwant:\n%s", i, snippets[i].code, got, snippets[i].want)
		}
	}
}

// Given go/README.md, when it is read, then each function has its own section with every part.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	readme := readGoFile(t, "README.md")
	source := readDocsFile(t, "go/moves_test.go")
	_, source, _ = strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(")
	names := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)`).FindAllStringSubmatch(source, -1)
	if len(names) != 31 {
		t.Fatalf("function map: got %d entries, want 31", len(names))
	}
	for _, name := range names {
		_, rest, ok := strings.Cut(readme, "\n### `"+name[2]+"`\n")
		if !ok {
			t.Errorf("README.md: no section for %s", name[2])
			continue
		}
		section, _, _ := strings.Cut(rest, "\n### ")
		for _, part := range []string{"**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"} {
			if !strings.Contains(section, part) {
				t.Errorf("README.md: section %s has no %s", name[2], part)
			}
		}
	}
}

package knots

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// repoPath returns the path of rel, a path from the repository root (the parent of the folder with go.mod).
// A missing path fails the test when RICEMATH_REPO_TESTS is 1, else it skips the test.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("%s: go.mod not found above the test folder", rel)
		}
		dir = parent
	}
	path := filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel))
	if _, e := os.Stat(path); e != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing file of the repository (%v)", rel, e)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir opens the folder rel of the repository.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

// resolveReplay maps a path under tests/ to the repository file and keeps other paths as they are.
func resolveReplay(t *testing.T, path string) string {
	t.Helper()
	if strings.HasPrefix(path, "tests/") {
		return repoPath(t, path)
	}
	return path
}

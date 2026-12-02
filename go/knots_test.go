package knots

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Version %q differs from Cargo.toml", Version)
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-knots-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "crossings", Reason: "too many"}
	missing := &NoValueError{Reason: "overflow"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input crossings: too many"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: overflow"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) || tc.err.Error() != tc.text {
			t.Fatalf("error contract: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields did not survive wrapping")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("NoValueError fields did not survive wrapping")
	}
}

func TestFixtureRead(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	columns := []string{"function", "case", "pd", "braid", "ints", "error", "o", "x"}
	if len(table.Rows) != 1853 || !reflect.DeepEqual(table.Columns, columns) {
		t.Fatalf("fixture shape: %d rows, columns %v", len(table.Rows), table.Columns)
	}
	for i, name := range columns {
		if table.Col(name) != i {
			t.Fatalf("column %q", name)
		}
	}
	if table.Col("absent") != -1 {
		t.Fatal("absent column found")
	}
	path := filepath.Join(t.TempDir(), "valid.tsv")
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n# between rows\r\nx\t"), 0o600); err != nil {
		t.Fatal(err)
	}
	valid, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(valid.Columns, []string{"a", "b"}) || !reflect.DeepEqual(valid.Rows, [][]string{{"x", ""}}) {
		t.Fatalf("comments, CRLF, empty fields, or final newline: %+v", valid)
	}
	for _, text := range []string{"a\tb\nmissing\n", "a\tb\nx\ty\tz\n", "# comments only\n", ""} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent.tsv")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, text := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(text)
		if (err != nil) != (text == "bad") || ok != (text != "-" && text != "bad") {
			t.Fatalf("Float(%q): %v, %v, %v", text, v, ok, err)
		}
		if text == "nan" && !math.IsNaN(v) || text == "inf" && !math.IsInf(v, 1) || text == "-inf" && !math.IsInf(v, -1) || text == "1.25" && v != 1.25 {
			t.Fatalf("Float(%q): %v", text, v)
		}
	}
	values, err := fixture.Floats("1.25;-2;3", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2, 3}) {
		t.Fatalf("Floats: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ";"); err != nil || len(values) != 0 {
		t.Fatalf("missing list: %v, %v", values, err)
	}
	for _, text := range []string{"bad", "1;-", ""} {
		if _, err := fixture.Floats(text, ";"); err == nil {
			t.Fatalf("accepted malformed list %q", text)
		}
	}
}

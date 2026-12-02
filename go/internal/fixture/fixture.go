// Package fixture reads the shared tab-separated oracle tables.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds column names and rows in their original order.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects missing headers or inconsistent row widths.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // The caller selects a local fixture path.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for line, text := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		text = strings.TrimSuffix(text, "\r")
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			if text == "" {
				return nil, fmt.Errorf("fixture %s: empty header", path)
			}
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s line %d: got %d fields, want %d", path, line+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: no column line", path)
	}
	return table, nil
}

// Col returns the index of name, or -1 if it is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a scalar, including nan and signed infinity; '-' means absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture float %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; '-' means no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, 0, len(parts))
	for _, part := range parts {
		v, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list %q: absent element", field)
		}
		values = append(values, v)
	}
	return values, nil
}

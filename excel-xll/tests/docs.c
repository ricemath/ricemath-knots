/* Check the guide against registered names and live exported UDF results. */
#include "xll_abi.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>

typedef XLOPER12 * (WINAPI *docs_udf_fn)(XLOPER12 *);
static const char *const docs_names[] = {
#define UDF(name, id, shape, help) "KNOTS." #id,
#include "udf_list.h"
#undef UDF
};

static int docs_example_line(HMODULE module, XLOPER12 *input, const char *procedure,
                             const char *label, int error, char *line, size_t capacity) {
    FARPROC proc = GetProcAddress(module, procedure);
    docs_udf_fn call = NULL;
    memcpy((void *)&call, (const void *)&proc, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "XLL docs: missing export %s\n", procedure); return 0; }
    const XLOPER12 *result = call(input);
    if (result == NULL) { return 0; }
    int written = 0;
    if (error != 0) {
        if (result->xltype != xltypeErr || result->val.err != xlerrNum) { return 0; }
        written = snprintf(line, capacity, "%s: #NUM!", label);
    } else {
        if (result->xltype != xltypeNum) { return 0; }
        written = snprintf(line, capacity, "%s: %.12g", label, result->val.num);
    }
    return written > 0 && (size_t)written < capacity;
}
static int docs_example(HMODULE module, XLOPER12 *input, char lines[4][160]) {
    XLOPER12 invalid = *input;
    invalid.val.array.columns = 3;
    return docs_example_line(module, input, "xll_writhe", "KNOTS.WRITHE", 0, lines[0], 160) &&
           docs_example_line(module, input, "xll_knot_determinant", "KNOTS.KNOT_DETERMINANT", 0, lines[1], 160) &&
           docs_example_line(module, input, "xll_seifert_circle_count", "KNOTS.SEIFERT_CIRCLE_COUNT", 0, lines[2], 160) &&
           docs_example_line(module, &invalid, "xll_writhe", "KNOTS.WRITHE (three columns)", 1, lines[3], 160);
}
static int docs_read_line(FILE *doc, char *line, size_t capacity, unsigned *number) {
    if (fgets(line, (int)capacity, doc) == NULL) { return 0; }
    ++*number;
    size_t end = strcspn(line, "\r\n");
    if (end == capacity - 1) { return 0; }
    line[end] = '\0';
    return 1;
}
static unsigned docs_compare(FILE *doc, char lines[4][160], unsigned *number) {
    char line[4096] = {0};
    for (size_t i = 0; i <= 4; ++i) {
        const char *expected = i < 4 ? lines[i] : "```";
        if (!docs_read_line(doc, line, sizeof(line), number) || strcmp(line, expected) != 0) {
            (void)fprintf(stderr, "docs/excel-xll.md:%u: first differing line\n  document: %s\n  harness:  %s\n",
                          *number, line, expected);
            return 1;
        }
    }
    return 0;
}
static void docs_name_line(const char *line, unsigned *documented) {
    for (size_t i = 0; i < sizeof(docs_names) / sizeof(*docs_names); ++i) {
        char entry[128];
        (void)snprintf(entry, sizeof(entry), "| `%s` |", docs_names[i]);
        if (strncmp(line, entry, strlen(entry)) == 0) { ++documented[i]; }
    }
}
/* Included by the harness; also compile independently to check all declarations. */
static inline unsigned docs_check(HMODULE module, XLOPER12 *input) {
    char lines[4][160] = {{0}};
    if (!docs_example(module, input, lines)) { (void)fprintf(stderr, "XLL docs: example UDF failed\n"); return 1; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    FILE *doc = fopen("docs/excel-xll.md", "r");
    if (doc == NULL) { (void)fprintf(stderr, "XLL docs: cannot open docs/excel-xll.md\n"); return 1; }
    unsigned documented[sizeof(docs_names) / sizeof(*docs_names)] = {0};
    unsigned number = 0;
    unsigned errors = 0;
    unsigned examples = 0;
    char line[4096];
    while (docs_read_line(doc, line, sizeof(line), &number)) {
        docs_name_line(line, documented);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples;
            if (!docs_read_line(doc, line, sizeof(line), &number) || strcmp(line, "```text") != 0) {
                (void)fprintf(stderr, "docs/excel-xll.md:%u: expected text fence, found %s\n", number, line);
                ++errors;
                break;
            }
            errors += docs_compare(doc, lines, &number);
            if (errors != 0) { break; }
        }
    }
    if (ferror(doc) != 0) { ++errors; }
    if (fclose(doc) != 0) { ++errors; }
    if (examples != 1) { (void)fprintf(stderr, "XLL docs: expected one example block, found %u\n", examples); ++errors; }
    for (size_t i = 0; i < sizeof(docs_names) / sizeof(*docs_names); ++i) {
        if (documented[i] != 1) {
            (void)fprintf(stderr, "XLL docs: %s has %u function table rows\n", docs_names[i], documented[i]);
            ++errors;
        }
    }
    return errors;
}

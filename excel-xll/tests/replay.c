/* Fixture replay is included by the harness so the existing gate links it. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_knots.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stdlib.h>
#include <inttypes.h>
static const char *const fixture_names[] = {
    "alexander_polynomial", "conway_polynomial", "knot_determinant", "arf_invariant", "braid_closure", "exponent_sum",
    "fox_coloring_count", "is_tricolorable", "fox_coloring_count_mod", "is_fox_colorable", "handle_reduce", "is_trivial_braid",
    "braids_equal", "sigma_compare", "burau_matrix", "component_count", "writhe", "linking_number", "kauffman_bracket",
    "jones_polynomial", "all_a_state_circles", "all_b_state_circles", "is_plus_adequate", "is_minus_adequate", "homfly_polynomial",
    "braid_index_lower_bound", "mirror", "seifert_circle_count", "is_alternating", "kink_count", "remove_kinks"
};
static size_t decode_values(const char *field, double *values, size_t capacity) {
    if (strcmp(field, "-") == 0) { return 0; }
    size_t count = 0; char *end = NULL;
    while (*field != '\0' && count < capacity) {
        uint64_t bits = strtoull(field, &end, 16);
        if (end - field != 16 || (*end != ',' && *end != '\0')) { return capacity + 1; }
        memcpy(&values[count++], &bits, sizeof(bits));
        if (*end == '\0') { return count; } field = end + 1;
    }
    return capacity + 1;
}
static double wide_number(double value, int is_signed) {
    uint64_t bits = 0; memcpy(&bits, &value, sizeof(bits));
    if (is_signed != 0) { int64_t signed_bits = 0; memcpy(&signed_bits, &bits, sizeof(bits)); return (double)signed_bits; }
    return (double)bits;
}
static size_t numeric_polys(double *values, size_t count) {
    size_t offset = 0;
    while (offset + 2 <= count) {
        double length = values[offset + 1];
        if (!(length >= 0 && length <= 128) || length != (double)(size_t)length || (size_t)length > count - offset - 2) { return count + 1; }
        for (size_t i = 0; i < (size_t)length; ++i) { values[offset + 2 + i] = wide_number(values[offset + 2 + i], 1); }
        offset += (size_t)length + 2;
    }
    return offset == count ? count : count + 1;
}
static size_t numeric_results(unsigned id, double *values, size_t count) {
    if (id == 2 && count == 1) { values[0] = wide_number(values[0], 0); }
    if ((id == 6 || id == 8) && count == 2) { values[0] = wide_number(values[0], 0) + wide_number(values[1], 0) * 18446744073709551616.0; return 1; }
    if (id == 24 && count > 0) { for (size_t i = 3; i < count; i += 3) { values[i] = wide_number(values[i], 1); } }
    if (id == 0 || id == 1 || id == 18 || id == 19 || id == 14) { return numeric_polys(values, count); }
    return count;
}
typedef XLOPER12 * (WINAPI *pair_fn)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *scalar_fn)(XLOPER12 *, double);
typedef XLOPER12 * (WINAPI *indices_fn)(XLOPER12 *, double, double);
static XLOPER12 range_of(XLOPER12 *cells, const double *values, size_t count, int columns) {
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 out = {0}; out.xltype = xltypeMulti; out.val.array.lparray = cells;
    out.val.array.rows = (int32_t)(count / (size_t)columns); out.val.array.columns = columns; return out;
}
static XLOPER12 *fixture_call(HMODULE module, unsigned id, const double *args, size_t count) {
    char name[96]; (void)snprintf(name, sizeof(name), "xll_%s", fixture_names[id]);
    FARPROC proc = GetProcAddress(module, name); if (proc == NULL) { return NULL; }
    static XLOPER12 cells[512];
    size_t offset = 0; if (id == 6 || id == 8 || id == 9) { offset = 1; } if (id == 17) { offset = 2; }
    int braid = id == 4 || id == 5 || (id >= 10 && id <= 14);
    if (count < offset) { return NULL; }
    if (id == 12 || id == 13) {
        if (count < 3 || !(args[0] >= 0 && args[0] <= 64) || args[0] != (double)(size_t)args[0] || (size_t)args[0] + 3 > count) { return NULL; }
        static XLOPER12 other[512]; static XLOPER12 a; static XLOPER12 b; size_t length = (size_t)args[0] + 1;
        a = range_of(cells, args + 1, length, 1); b = range_of(other, args + length + 1, count - length - 1, 1);
        pair_fn call = NULL; memcpy((void *)&call, (const void *)&proc, sizeof(call)); return call(&a, &b);
    }
    static XLOPER12 input; input = range_of(cells, args + offset, count - offset, braid != 0 ? 1 : 4);
    if (offset == 1) { scalar_fn call = NULL; memcpy((void *)&call, (const void *)&proc, sizeof(call)); return call(&input, args[0]); }
    if (offset == 2) { indices_fn call = NULL; memcpy((void *)&call, (const void *)&proc, sizeof(call)); return call(&input, args[0], args[1]); }
    udf_fn call = NULL; memcpy((void *)&call, (const void *)&proc, sizeof(call)); return call(&input);
}
static uint64_t double_bits(double value) { uint64_t bits = 0; memcpy(&bits, &value, sizeof(bits)); return bits; }
static int equal_result(const XLOPER12 *actual, const double *expected, size_t count, int status) {
    if (actual == NULL) { return 0; }
    if (status != 0) { int kind = rm_knots_error_kind(status); return actual->xltype == xltypeErr && actual->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue); }
    if (actual->xltype == xltypeNum) { return count == 1 && double_bits(actual->val.num) == double_bits(expected[0]); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)count || actual->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (actual->val.array.lparray[i].xltype != xltypeNum || double_bits(actual->val.array.lparray[i].val.num) != double_bits(expected[i])) { return 0; } }
    return 1;
}
/* A successful fixture also compares the adapter with the actual C export. */
typedef struct { rm_knots_pd pd; rm_knots_braid a; rm_knots_braid b; uint32_t modulus; size_t i; size_t j; } native_input;
static size_t native_poly(double *values, const rm_knots_laurent *p) { values[0] = p->low; values[1] = p->len; for (uint32_t i = 0; i < p->len; ++i) { values[i + 2] = (double)p->coeffs[i]; } return p->len + 2; }
static size_t native_pd(double *values, const rm_knots_pd *pd) { values[0] = pd->count; for (uint32_t i = 0; i < pd->count; ++i) { for (uint32_t j = 0; j < 4; ++j) { values[1 + i * 4 + j] = pd->crossings[i][j]; } values[1 + pd->count * 4 + i] = pd->signs[i]; } return 1 + pd->count * 5; }
static size_t native_word(double *values, const rm_knots_braid *b) { values[0] = b->strands; values[1] = b->len; for (uint32_t i = 0; i < b->len; ++i) { values[i + 2] = b->letters[i]; } return b->len + 2; }
static size_t native_poly2(double *values, const rm_knots_poly2 *p) { size_t count = 0; for (int v = 0; v < 64; ++v) { for (int z = 0; z < 32; ++z) { if (p->coeffs[v][z] != 0) { values[1 + count * 3] = v - 32; values[2 + count * 3] = z - 12; values[3 + count * 3] = (double)p->coeffs[v][z]; ++count; } } } values[0] = (double)count; return 1 + count * 3; }
#define NATIVE(name, type, invoke, encode) \
static size_t native_##name(const native_input *input, double *values) { static type out; int32_t code = (invoke); if (code != 0) { return 0; } return (encode); }
/* Version has a text test, so it has no numeric fixture adapter. */
#define native_version NULL
#define NATIVE_VERSION(n)
#define NATIVE_POLY(n) NATIVE(n, rm_knots_laurent, rm_knots_##n(&input->pd, &out, NULL), native_poly(values, &out))
#define NATIVE_I32(n) NATIVE(n, int32_t, rm_knots_##n(&input->pd, &out, NULL), (values[0] = out, 1))
#define NATIVE_U64(n) NATIVE(n, uint64_t, rm_knots_##n(&input->pd, &out, NULL), (values[0] = (double)out, 1))
#define NATIVE_SIZE(n) NATIVE(n, size_t, rm_knots_##n(&input->pd, &out, NULL), (values[0] = (double)out, 1))
#define NATIVE_PD(n) NATIVE(n, rm_knots_pd, rm_knots_##n(&input->pd, &out, NULL), native_pd(values, &out))
#define NATIVE_POLY2(n) NATIVE(n, rm_knots_poly2, rm_knots_##n(&input->pd, &out, NULL), native_poly2(values, &out))
#define NATIVE_B_PD(n) NATIVE(n, rm_knots_pd, rm_knots_##n(&input->a, &out, NULL), native_pd(values, &out))
#define NATIVE_B_I32(n) NATIVE(n, int32_t, rm_knots_##n(&input->a, &out, NULL), (values[0] = out, 1))
#define NATIVE_B_WORD(n) NATIVE(n, rm_knots_braid, rm_knots_##n(&input->a, &out, NULL), native_word(values, &out))
#define NATIVE_PAIR(n) NATIVE(n, int32_t, rm_knots_##n(&input->a, &input->b, &out, NULL), (values[0] = out, 1))
#define NATIVE_MODBOOL(n) NATIVE(n, int32_t, rm_knots_##n(&input->pd, input->modulus, &out, NULL), (values[0] = out, 1))
#define NATIVE_LINK(n) NATIVE(n, int32_t, rm_knots_##n(&input->pd, input->i, input->j, &out, NULL), (values[0] = out, 1))
typedef struct { uint64_t lo; uint64_t hi; } native_wide;
#define NATIVE_COUNT(n) NATIVE(n, native_wide, rm_knots_##n(&input->pd, input->modulus, &out.lo, &out.hi, NULL), (values[0] = (double)out.lo + (double)out.hi * 18446744073709551616.0, 1))
typedef struct { rm_knots_pd pd; size_t circles; } native_removed;
#define NATIVE_REMOVED(n) NATIVE(n, native_removed, rm_knots_##n(&input->pd, &out.pd, &out.circles, NULL), (values[native_pd(values, &out.pd)] = (double)out.circles, 2 + out.pd.count * 5))
typedef struct { uint64_t work[33280]; rm_knots_laurent polys[256]; size_t written; } native_matrix;
static size_t native_matrix_values(double *values, const native_matrix *m) { size_t count = 0; for (size_t i = 0; i < m->written; ++i) { count += native_poly(values + count, &m->polys[i]); } return count; }
#define NATIVE_B_MATRIX(n) NATIVE(n, native_matrix, rm_knots_##n(&input->a, out.work, 256, out.polys, &out.written, NULL), native_matrix_values(values, &out))
#define UDF(name, id, shape, help) NATIVE_##shape(name)
#include "udf_list.h"
#undef UDF
static const struct { const char *name; size_t (*call)(const native_input *, double *); } native_calls[] = {
#define UDF(name, id, shape, help) {#name, native_##name},
#include "udf_list.h"
#undef UDF
};
static void native_braid(rm_knots_braid *b, const double *args, size_t count) { b->strands = (uint32_t)args[0]; b->len = (uint32_t)(count - 1); for (uint32_t i = 0; i < b->len; ++i) { b->letters[i] = (int8_t)args[i + 1]; } }
static native_input native_arguments(unsigned id, const double *args, size_t count) {
    native_input input = {0};
    if (id == 12 || id == 13) { size_t first = (size_t)args[0] + 1; native_braid(&input.a, args + 1, first); native_braid(&input.b, args + first + 1, count - first - 1); }
    else if (id == 4 || id == 5 || (id >= 10 && id <= 14)) { native_braid(&input.a, args, count); }
    else {
        size_t offset = 0; if (id == 6 || id == 8 || id == 9) { input.modulus = (uint32_t)args[0]; offset = 1; }
        if (id == 17) { input.i = (size_t)args[0]; input.j = (size_t)args[1]; offset = 2; }
        input.pd.count = (uint32_t)((count - offset) / 4);
        for (uint32_t i = 0; i < input.pd.count; ++i) { for (uint32_t j = 0; j < 4; ++j) { input.pd.crossings[i][j] = (uint8_t)args[offset + (size_t)i * 4 + j]; } }
    }
    return input;
}
static int native_matches(unsigned id, const double *args, size_t count, const double *expected, size_t length) {
    native_input input = native_arguments(id, args, count); static double values[33280];
    for (size_t i = 0; i < sizeof(native_calls) / sizeof(*native_calls); ++i) { if (strcmp(native_calls[i].name, fixture_names[id]) == 0) {
        if (native_calls[i].call == NULL || native_calls[i].call(&input, values) != length) { return 0; }
        for (size_t j = 0; j < length; ++j) { if (double_bits(values[j]) != double_bits(expected[j])) { return 0; } } return 1;
    } } return 0;
}
static int registered_procedure(const char *name) {
    for (size_t i = 0; i < sizeof(procedures) / sizeof(*procedures); ++i) { if (strcmp(name, procedures[i]) == 0) { return 1; } }
    return 0;
}
static unsigned replay_row(HMODULE module, char *line, unsigned *skipped, unsigned *valid) {
    char *fields[8] = {0}; char *cursor = line;
    for (size_t i = 0; i < 8; ++i) { fields[i] = cursor; char *tab = strchr(cursor, '\t'); if (i < 7 && tab == NULL) { return 1; } if (tab != NULL) { *tab = '\0'; cursor = tab + 1; } }
    unsigned id = (unsigned)strtoul(fields[2], NULL, 10);
    if (strcmp(fields[0], "R") != 0 || id >= sizeof(fixture_names) / sizeof(*fixture_names)) { return 1; }
    char name[96]; (void)snprintf(name, sizeof(name), "xll_%s", fixture_names[id]);
    if (registered_procedure(name) == 0) { ++*skipped; return 0; }
    if (GetProcAddress(module, name) == NULL) { (void)fprintf(stderr, "XLL: missing registered procedure %s\n", name); return 1; }
    double args[512] = {0}; static double expected[33280];
    size_t argc = decode_values(fields[4], args, 512); size_t count = decode_values(fields[5], expected, 33280);
    if (argc > 512 || count > 33280) { return 1; }
    size_t length = numeric_results(id, expected, count); int status = (int)strtol(fields[6], NULL, 10);
    int ok = length <= count && equal_result(fixture_call(module, id, args, argc), expected, length, status);
    if (ok != 0 && status == 0 && valid[id] == 0) { ok = native_matches(id, args, argc, expected, length); if (ok != 0) { ++valid[id]; } }
    return ok != 0 ? 0 : 1;
}
static unsigned replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "XLL: missing results file %s\n", path); return 1; }
    static char line[600000]; unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0; unsigned valid[31] = {0};
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); continue; }
        ++rows; unsigned failed = replay_row(module, line, &skipped, valid);
        if (failed != 0 && differences < 10) { (void)fprintf(stderr, "XLL replay difference at row %u\n", rows); } differences += failed;
    }
    if (ferror(file) != 0 || end != rows || rows == 0) { ++differences; } (void)fclose(file);
    for (size_t i = 0; i < 31; ++i) { char proc[96]; (void)snprintf(proc, sizeof(proc), "xll_%s", fixture_names[i]); if (GetProcAddress(module, proc) != NULL && valid[i] == 0) { (void)fprintf(stderr, "XLL: no successful replay for rm_knots_%s\n", fixture_names[i]); ++differences; } }
    (void)printf("XLL replay: %u rows, %u skipped, %u differences\n", rows, skipped, differences); return differences;
}
static unsigned export_coverage(void) {
    FILE *file = fopen("capi/include/ricemath_knots.h", "r"); if (file == NULL) { return 1; }
    char line[1024]; unsigned missing = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        char name[96]; if (sscanf(line, "int32_t rm_knots_%95[a-z_](", name) != 1 || strcmp(name, "error_kind") == 0) { continue; }
        char proc[112]; (void)snprintf(proc, sizeof(proc), "xll_%s", name);
        if (registered_procedure(proc) == 0) { (void)fprintf(stderr, "XLL: missing row for rm_knots_%s\n", name); ++missing; }
    }
    (void)fclose(file); return missing;
}

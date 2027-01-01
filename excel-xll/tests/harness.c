/* XLL registration and UDF contract checks; no Excel installation required. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_knots.h"
#include "docs.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
static unsigned registered;
static unsigned failures;
static unsigned frees;
static const char *const names[] = {
#define UDF(name, id, shape, help) "KNOTS." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const procedures[] = {
#define UDF(name, id, shape, help) "xll_" #name,
#include "udf_list.h"
#undef UDF
};
static const char *const shapes[] = {
#define UDF(name, id, shape, help) #shape,
#include "udf_list.h"
#undef UDF
};
static const char *expected_type(const char *shape) {
    if (strcmp(shape, "VERSION") == 0) { return "Q$"; }
    if (strcmp(shape, "PAIR") == 0) { return "QQQ$"; }
    if (strcmp(shape, "COUNT") == 0 || strcmp(shape, "MODBOOL") == 0) { return "QQB$"; }
    return strcmp(shape, "LINK") == 0 ? "QQBB$" : "QQ$";
}
static unsigned seen[sizeof(names) / sizeof(*names)];
static void check(int ok) { if (!ok) { ++failures; } }
static int text_equal(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR path[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName && result != NULL) { result->xltype = xltypeStr; result->val.str = path; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && result != NULL && args != NULL && args[0] != NULL) { *result = *args[0]; result->xltype |= xlbitXLFree; return xlretSuccess; }
    if (fn == xlfRegister && count == 10 && args != NULL && result != NULL) {
        unsigned matches = 0;
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
            if (text_equal(args[3], names[i])) { ++seen[i]; ++matches; check(text_equal(args[1], procedures[i])); check(text_equal(args[2], expected_type(shapes[i]))); }
        }
        check(matches == 1 && text_equal(args[6], "ricemath knots"));
        check(args[4]->xltype == xltypeStr && args[9]->xltype == xltypeStr);
        ++registered; result->xltype = xltypeNum; result->val.num = (double)registered; return xlretSuccess;
    }
    return 1;
}
typedef XLOPER12 * (WINAPI *udf_fn)(XLOPER12 *);
typedef int (WINAPI *auto_fn)(void);
static FARPROC symbol(HMODULE module, const char *name) { FARPROC out = GetProcAddress(module, name); check(out != NULL); return out; }
static void compare_poly(const XLOPER12 *actual, const rm_knots_laurent *expected) {
    check(actual->xltype == xltypeMulti && actual->val.array.rows == 1 && actual->val.array.columns == (int32_t)expected->len + 2);
    if (actual->xltype != xltypeMulti || actual->val.array.lparray == NULL || actual->val.array.columns != (int32_t)expected->len + 2) { return; }
    const XLOPER12 *cells = actual->val.array.lparray;
    check(cells[0].val.num == (double)expected->low && cells[1].val.num == (double)expected->len);
    for (uint32_t i = 0; i < expected->len && i < RM_KNOTS_LAURENT_TERMS; ++i) { check(cells[i + 2].xltype == xltypeNum && cells[i + 2].val.num == (double)expected->coeffs[i]); }
}
#define VERIFY_POLY(name, result, pd) do { rm_knots_laurent expected = {0}; check(rm_knots_##name(pd, &expected, NULL) == 0); compare_poly(result, &expected); } while (0)
#define VERIFY_U64(name, result, pd) do { uint64_t expected = 0; check(rm_knots_##name(pd, &expected, NULL) == 0); check((result)->xltype == xltypeNum && (result)->val.num == (double)expected); } while (0)
#define VERIFY_I32(name, result, pd) do { int32_t expected = 0; check(rm_knots_##name(pd, &expected, NULL) == 0); check((result)->xltype == xltypeNum && (result)->val.num == (double)expected); } while (0)
#define TEST(name, shape) \
static void test_##name(HMODULE module, XLOPER12 *input, const rm_knots_pd *pd) { \
    FARPROC proc = symbol(module, "xll_" #name); udf_fn call = NULL; memcpy((void *)&call, (const void *)&proc, sizeof(call)); \
    if (call != NULL) { const XLOPER12 *result = call(input); VERIFY_##shape(name, result, pd); \
        XLOPER12 *cells = input->val.array.lparray; double saved = cells[0].val.num; cells[0].val.num = 0; result = call(input); check(result->xltype == xltypeErr && result->val.err == xlerrNum); \
        cells[0].val.num = cells[1].val.num; result = call(input); check(result->xltype == xltypeErr && result->val.err == xlerrNum); cells[0].val.num = saved; \
        unsigned before = frees; input->val.array.columns = 3; result = call(input); check(result->xltype == xltypeErr && result->val.err == xlerrNum); check(frees == before + 1); input->val.array.columns = 4; } }
typedef XLOPER12 * (WINAPI *version_fn)(void);
#define TEST_VERSION(name) \
static void test_##name(HMODULE module, XLOPER12 *input, const rm_knots_pd *pd) { (void)input; (void)pd; \
    FARPROC proc = symbol(module, "xll_" #name); version_fn call = NULL; memcpy((void *)&call, (const void *)&proc, sizeof(call)); \
    if (call != NULL) { const XLOPER12 *result = call(); const char *expected = rm_knots_##name(); check(expected != NULL && expected[0] != '\0' && text_equal(result, expected)); } }
#define TEST_POLY(n) TEST(n, POLY)
#define TEST_U64(n) TEST(n, U64)
#define TEST_I32(n) TEST(n, I32)
#define TEST_SIZE(n)
#define TEST_PD(n)
#define TEST_POLY2(n)
#define TEST_B_PD(n)
#define TEST_B_I32(n)
#define TEST_B_WORD(n)
#define TEST_B_MATRIX(n)
#define TEST_PAIR(n)
#define TEST_COUNT(n)
#define TEST_MODBOOL(n)
#define TEST_LINK(n)
#define TEST_REMOVED(n)
#define UDF(name, id, shape, help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
/* Fixture replay lives in this translation unit; the fixed gate compiles only harness.c. */
#include <stdlib.h>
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

int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    FARPROC proc = symbol(module, "xlAutoOpen"); auto_fn open_fn = NULL; memcpy((void *)&open_fn, (const void *)&proc, sizeof(open_fn));
    if (open_fn == NULL) { return 1; }
    check(open_fn() == 1); failures += export_coverage(); failures += replay(module, argv[2]); check(registered == sizeof(names) / sizeof(*names));
    for (size_t i = 0; i < sizeof(seen) / sizeof(*seen); ++i) { check(seen[i] == 1); (void)symbol(module, procedures[i]); }
    rm_knots_braid braid = {0}; braid.strands = 2; braid.len = 3;
    for (uint32_t i = 0; i < braid.len; ++i) { braid.letters[i] = 1; }
    rm_knots_pd pd = {0}; check(rm_knots_braid_closure(&braid, &pd, NULL) == 0);
    XLOPER12 cells[RM_KNOTS_MAX_CROSSINGS * 4] = {0};
    for (uint32_t i = 0; i < pd.count; ++i) { for (uint32_t j = 0; j < 4; ++j) { cells[i * 4 + j].xltype = xltypeNum; cells[i * 4 + j].val.num = pd.crossings[i][j]; } }
    XLOPER12 input = {0}; input.xltype = xltypeMulti; input.val.array.lparray = cells; input.val.array.rows = (int32_t)pd.count; input.val.array.columns = 4;
    failures += docs_check(module, &input);
#define RUN_POLY(n) test_##n(module, &input, &pd);
#define RUN_VERSION(n) RUN_POLY(n)
#define RUN_U64(n) RUN_POLY(n)
#define RUN_I32(n) RUN_POLY(n)
#define RUN_SIZE(n)
#define RUN_PD(n)
#define RUN_POLY2(n)
#define RUN_B_PD(n)
#define RUN_B_I32(n)
#define RUN_B_WORD(n)
#define RUN_B_MATRIX(n)
#define RUN_PAIR(n)
#define RUN_COUNT(n)
#define RUN_MODBOOL(n)
#define RUN_LINK(n)
#define RUN_REMOVED(n)
#define UDF(name, id, shape, help) RUN_##shape(name)
#include "udf_list.h"
#undef UDF
    proc = symbol(module, "xlAutoClose"); auto_fn close_fn = NULL;
    memcpy((void *)&close_fn, (const void *)&proc, sizeof(close_fn));
    if (close_fn != NULL) { check(close_fn() == 1); }
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: %u registrations, %u failures\n", registered, failures);
    return failures == 0 ? 0 : 1;
}

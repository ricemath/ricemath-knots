/* XLL registration and UDF contract checks; no Excel installation required. */
#include "xll_abi.h"
#include "ricemath_knots.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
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
#include "replay.c" // NOLINT(bugprone-suspicious-include): The gate builds one harness translation unit containing the replay.
#include "docs.c" // NOLINT(bugprone-suspicious-include): The gate builds one harness translation unit containing the documentation check.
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

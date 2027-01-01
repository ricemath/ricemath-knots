/* Native Excel adapter over the C library. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_knots.h"
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
static excel12_fn excel;
/* MdCallBack12 takes count and operands before the result pointer. */
static int excel12v(int fn, XLOPER12 *result, int count, XLOPER12 **args) {
    return excel(fn, count, args, result);
}
static _Thread_local XLOPER12 answer;
static _Thread_local XLOPER12 terms[RM_KNOTS_MAX_STRANDS * RM_KNOTS_MAX_STRANDS * (RM_KNOTS_LAURENT_TERMS + 2)];
static XLOPER12 *error_result(int32_t code) {
    int32_t kind = rm_knots_error_kind(code);
    answer.xltype = xltypeErr;
    answer.val.err = (kind == RM_KNOTS_INVALID_INPUT || kind == RM_KNOTS_NO_VALUE) ? xlerrNum : xlerrValue;
    return &answer;
}
static int read_pd(XLOPER12 *input, rm_knots_pd *pd) {
    if (excel == NULL || input == NULL) { return RM_KNOTS_NULL_POINTER; }
    XLOPER12 converted = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.integer = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    int status = RM_KNOTS_INVALID_INPUT;
    int ret = excel12v(xlCoerce, &converted, 2, args);
    if (ret == xlretSuccess && (converted.xltype & ~((uint32_t)xlbitXLFree)) == xltypeMulti && converted.val.array.lparray != NULL &&
        converted.val.array.rows >= 0 && converted.val.array.rows <= RM_KNOTS_MAX_CROSSINGS && converted.val.array.columns == 4) {
        pd->count = (uint32_t)converted.val.array.rows;
        status = RM_KNOTS_OK;
        for (uint32_t i = 0; i < pd->count && status == RM_KNOTS_OK; ++i) {
            for (uint32_t j = 0; j < 4; ++j) {
                const XLOPER12 *cell = &converted.val.array.lparray[i * 4 + j];
                double value = cell->val.num;
                if (cell->xltype != xltypeNum || !(value >= 1 && value <= 128) || value != (double)(uint8_t)value) { status = RM_KNOTS_INVALID_INPUT; break; }
                pd->crossings[i][j] = (uint8_t)value;
            }
        }
    }
    if ((converted.xltype & xlbitXLFree) != 0) { XLOPER12 *owned[] = {&converted}; (void)excel12v(xlFree, NULL, 1, owned); }
    return status;
}
static XLOPER12 *number_result(double value) { answer.xltype = xltypeNum; answer.val.num = value; return &answer; }
static XLOPER12 *poly_result(const rm_knots_laurent *value) {
    if (value->len > RM_KNOTS_LAURENT_TERMS) { return error_result(RM_KNOTS_NO_VALUE); }
    terms[0].xltype = xltypeNum; terms[0].val.num = (double)value->low;
    terms[1].xltype = xltypeNum; terms[1].val.num = (double)value->len;
    for (uint32_t i = 0; i < value->len; ++i) { terms[i + 2].xltype = xltypeNum; terms[i + 2].val.num = (double)value->coeffs[i]; }
    answer.xltype = xltypeMulti; answer.val.array.lparray = terms; answer.val.array.rows = 1; answer.val.array.columns = (int32_t)value->len + 2;
    return &answer;
}
static int checked(double value, double maximum) { return value >= 0 && value <= maximum && value == (double)(uint64_t)value; }
static int braid_cells(const XLOPER12 *input, rm_knots_braid *b) {
    if ((input->xltype & ~((uint32_t)xlbitXLFree)) != xltypeMulti || input->val.array.lparray == NULL || input->val.array.rows <= 0 || input->val.array.columns <= 0) { return RM_KNOTS_INVALID_INPUT; }
    int64_t count = (int64_t)input->val.array.rows * input->val.array.columns;
    if (count > RM_KNOTS_MAX_LETTERS + 1) { return RM_KNOTS_INVALID_INPUT; }
    const XLOPER12 *cells = input->val.array.lparray;
    if (cells[0].xltype != xltypeNum || !checked(cells[0].val.num, 16) || cells[0].val.num < 2) { return RM_KNOTS_INVALID_INPUT; }
    b->strands = (uint32_t)cells[0].val.num; b->len = (uint32_t)(count - 1);
    for (uint32_t i = 0; i < b->len; ++i) {
        double value = cells[i + 1].val.num;
        if (cells[i + 1].xltype != xltypeNum || !(value >= -15 && value <= 15) || value == 0 || value != (double)(int8_t)value) { return RM_KNOTS_INVALID_INPUT; }
        b->letters[i] = (int8_t)value;
    }
    return 0;
}
static int read_braid(XLOPER12 *input, rm_knots_braid *b) {
    if (excel == NULL || input == NULL) { return RM_KNOTS_NULL_POINTER; }
    XLOPER12 converted = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.integer = xltypeMulti;
    XLOPER12 *args[] = {input, &type}; int ret = excel12v(xlCoerce, &converted, 2, args);
    int status = ret == xlretSuccess ? braid_cells(&converted, b) : RM_KNOTS_INVALID_INPUT;
    if ((converted.xltype & xlbitXLFree) != 0) { XLOPER12 *owned[] = {&converted}; (void)excel12v(xlFree, NULL, 1, owned); } return status;
}
static void cell(size_t index, double value) { terms[index].xltype = xltypeNum; terms[index].val.num = value; }
static XLOPER12 *row_result(size_t count) { answer.xltype = xltypeMulti; answer.val.array.lparray = terms; answer.val.array.rows = 1; answer.val.array.columns = (int32_t)count; return &answer; }
static size_t diagram_result(const rm_knots_pd *pd) {
    cell(0, pd->count);
    for (uint32_t i = 0; i < pd->count; ++i) { for (uint32_t j = 0; j < 4; ++j) { cell(1 + i * 4 + j, pd->crossings[i][j]); } cell(1 + pd->count * 4 + i, pd->signs[i]); }
    return 1 + pd->count * 5;
}
static XLOPER12 *word_result(const rm_knots_braid *b) { cell(0, b->strands); cell(1, b->len); for (uint32_t i = 0; i < b->len; ++i) { cell(i + 2, b->letters[i]); } return row_result(b->len + 2); }
static XLOPER12 *two_poly_result(const rm_knots_poly2 *p) {
    size_t count = 0;
    for (int v = 0; v < 64; ++v) { for (int z = 0; z < 32; ++z) { if (p->coeffs[v][z] != 0) { cell(1 + count * 3, v - 32); cell(2 + count * 3, z - 12); cell(3 + count * 3, (double)p->coeffs[v][z]); ++count; } } }
    cell(0, (double)count); return row_result(1 + count * 3);
}
#define RETURN_POLY(v) poly_result(&(v))
#define RETURN_U64(v) number_result((double)(v))
#define RETURN_I32(v) number_result((double)(v))
#define RETURN_SIZE(v) number_result((double)(v))
#define RETURN_PD(v) row_result(diagram_result(&(v)))
#define RETURN_POLY2(v) two_poly_result(&(v))
#define RETURN_WORD(v) word_result(&(v))
#define DECLARE(name, args) __declspec(dllexport) XLOPER12 * WINAPI xll_##name args; XLOPER12 * WINAPI xll_##name args
#define SIMPLE(name, model, reader, type, result) \
DECLARE(name, (XLOPER12 *input)) { model in = {0}; type out = {0}; int32_t code = reader(input, &in); \
    if (code == 0) { code = rm_knots_##name(&in, &out, NULL); } if (code != 0) { return error_result(code); } return RETURN_##result(out); }
#define MAKE_POLY(n) SIMPLE(n, rm_knots_pd, read_pd, rm_knots_laurent, POLY)
#define MAKE_U64(n) SIMPLE(n, rm_knots_pd, read_pd, uint64_t, U64)
#define MAKE_I32(n) SIMPLE(n, rm_knots_pd, read_pd, int32_t, I32)
#define MAKE_SIZE(n) SIMPLE(n, rm_knots_pd, read_pd, size_t, SIZE)
#define MAKE_PD(n) SIMPLE(n, rm_knots_pd, read_pd, rm_knots_pd, PD)
#define MAKE_POLY2(n) SIMPLE(n, rm_knots_pd, read_pd, rm_knots_poly2, POLY2)
#define MAKE_B_PD(n) SIMPLE(n, rm_knots_braid, read_braid, rm_knots_pd, PD)
#define MAKE_B_I32(n) SIMPLE(n, rm_knots_braid, read_braid, int32_t, I32)
#define MAKE_B_WORD(n) SIMPLE(n, rm_knots_braid, read_braid, rm_knots_braid, WORD)
#define MAKE_PAIR(name) \
DECLARE(name, (XLOPER12 *a, XLOPER12 *b)) { rm_knots_braid left = {0}; rm_knots_braid right = {0}; int32_t out = 0; int32_t code = read_braid(a, &left); \
    if (code == 0) { code = read_braid(b, &right); } if (code == 0) { code = rm_knots_##name(&left, &right, &out, NULL); } return code == 0 ? number_result(out) : error_result(code); }
#define MAKE_COUNT(name) \
DECLARE(name, (XLOPER12 *input, double n)) { rm_knots_pd pd = {0}; uint64_t lo = 0; uint64_t hi = 0; int32_t code = read_pd(input, &pd); \
    if (!checked(n, UINT32_MAX)) { code = RM_KNOTS_INVALID_INPUT; } if (code == 0) { code = rm_knots_##name(&pd, (uint32_t)n, &lo, &hi, NULL); } \
    return code == 0 ? number_result((double)lo + (double)hi * 18446744073709551616.0) : error_result(code); }
#define MAKE_MODBOOL(name) \
DECLARE(name, (XLOPER12 *input, double n)) { rm_knots_pd pd = {0}; int32_t out = 0; int32_t code = read_pd(input, &pd); \
    if (!checked(n, UINT32_MAX)) { code = RM_KNOTS_INVALID_INPUT; } if (code == 0) { code = rm_knots_##name(&pd, (uint32_t)n, &out, NULL); } return code == 0 ? number_result(out) : error_result(code); }
#define MAKE_LINK(name) \
DECLARE(name, (XLOPER12 *input, double i, double j)) { rm_knots_pd pd = {0}; int32_t out = 0; int32_t code = read_pd(input, &pd); \
    if (!checked(i, 64) || !checked(j, 64)) { code = RM_KNOTS_INVALID_INPUT; } if (code == 0) { code = rm_knots_##name(&pd, (size_t)i, (size_t)j, &out, NULL); } return code == 0 ? number_result(out) : error_result(code); }
#define MAKE_REMOVED(name) \
DECLARE(name, (XLOPER12 *input)) { rm_knots_pd pd = {0}; rm_knots_pd out = {0}; size_t circles = 0; int32_t code = read_pd(input, &pd); \
    if (code == 0) { code = rm_knots_##name(&pd, &out, &circles, NULL); } if (code != 0) { return error_result(code); } size_t count = diagram_result(&out); cell(count, (double)circles); return row_result(count + 1); }
#define MAKE_B_MATRIX(name) \
DECLARE(name, (XLOPER12 *input)) { rm_knots_braid b = {0}; static _Thread_local uint64_t work[33280]; static _Thread_local rm_knots_laurent matrix[256]; size_t written = 0; int32_t code = read_braid(input, &b); \
    if (code == 0) { code = rm_knots_##name(&b, work, 256, matrix, &written, NULL); } if (code != 0) { return error_result(code); } size_t count = 0; \
    for (size_t i = 0; i < written; ++i) { cell(count++, matrix[i].low); cell(count++, matrix[i].len); for (uint32_t j = 0; j < matrix[i].len; ++j) { cell(count++, (double)matrix[i].coeffs[j]); } } return row_result(count); }
#define MAKE_VERSION(name) \
DECLARE(name, (void)) { static _Thread_local XCHAR buffer[256]; const char *value = rm_knots_##name(); \
    if (value == NULL) { return error_result(RM_KNOTS_NULL_POINTER); } size_t len = strlen(value); if (len > 255) { len = 255; } \
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)value[i]; } buffer[0] = (XCHAR)len; \
    answer.xltype = xltypeStr; answer.val.str = buffer; return &answer; }
#define UDF(name, id, shape, help) MAKE_##shape(name)
#include "udf_list.h"
#undef UDF
static const char *type_of(const char *shape) {
    if (strcmp(shape, "VERSION") == 0) { return "Q$"; }
    if (strcmp(shape, "PAIR") == 0) { return "QQQ$"; }
    if (strcmp(shape, "COUNT") == 0 || strcmp(shape, "MODBOOL") == 0) { return "QQB$"; }
    return strcmp(shape, "LINK") == 0 ? "QQBB$" : "QQ$";
}
static const char *args_of(const char *shape) {
    if (strcmp(shape, "VERSION") == 0) { return ""; }
    if (strcmp(shape, "PAIR") == 0) { return "a,b"; }
    if (strcmp(shape, "COUNT") == 0 || strcmp(shape, "MODBOOL") == 0) { return "pd,n"; }
    if (strcmp(shape, "LINK") == 0) { return "pd,i,j"; }
    return strncmp(shape, "B_", 2) == 0 ? "b" : "pd";
}
static void text(XLOPER12 *out, XCHAR *buffer, const char *value) {
    size_t len = strlen(value);
    if (len > 255) { len = 255; }
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)value[i]; }
    buffer[0] = (XCHAR)len; out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *shape, const char *help) {
    const char *values[] = {procedure, type_of(shape), name, args_of(shape), "1", "ricemath knots", "", "", help};
    XLOPER12 operands[10] = {0}; XCHAR buffers[9][256] = {{0}}; XLOPER12 *args[10] = {module};
    for (size_t i = 0; i < 9; ++i) {
        if (i == 4) { operands[i + 1].xltype = xltypeNum; operands[i + 1].val.num = 1; }
        else { text(&operands[i + 1], buffers[i], values[i]); }
        args[i + 1] = &operands[i + 1];
    }
    XLOPER12 result = {0};
    return excel12v(xlfRegister, &result, 10, args) == xlretSuccess && result.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(proc) == sizeof(excel), "callback pointer size");
    memcpy((void *)&excel, (const void *)&proc, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, "KNOTS." #id, #shape, help);
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module}; (void)excel12v(xlFree, NULL, 1, args);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 * WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 * WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || !((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.integer == 1))) { return error_result(RM_KNOTS_NULL_POINTER); }
    text(&answer, buffer, "ricemath knots"); return &answer;
}

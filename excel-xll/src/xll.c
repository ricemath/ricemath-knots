/* Native Excel adapter over the C library. */
#include "xll_abi.h"
#include "ricemath_knots.h"
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
static excel12_fn excel;
/* MdCallBack12 takes count and operands before the result pointer. */
static int excel12v(int fn, XLOPER12 *result, int count, XLOPER12 **args) {
    return excel(fn, count, args, result);
}
static _Thread_local XLOPER12 answer;
static _Thread_local XLOPER12 terms[RM_KNOTS_LAURENT_TERMS + 2];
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
#define RESULT_POLY rm_knots_laurent
#define RESULT_U64 uint64_t
#define RESULT_I32 int32_t
#define RETURN_POLY(value) poly_result(&(value))
#define RETURN_U64(value) number_result((double)(value))
#define RETURN_I32(value) number_result((double)(value))
#define UDF(name, id, shape, help) \
__declspec(dllexport) XLOPER12 * WINAPI xll_##name(XLOPER12 *input); \
XLOPER12 * WINAPI xll_##name(XLOPER12 *input) { \
    rm_knots_pd pd = {0}; RESULT_##shape out = {0}; int32_t code = read_pd(input, &pd); \
    if (code == RM_KNOTS_OK) { code = rm_knots_##name(&pd, &out, NULL); } \
    if (code != RM_KNOTS_OK) { return error_result(code); } return RETURN_##shape(out); }
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *out, XCHAR *buffer, const char *value) {
    size_t len = strlen(value);
    if (len > 255) { len = 255; }
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)value[i]; }
    buffer[0] = (XCHAR)len; out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *help) {
    const char *values[] = {procedure, "QQ$", name, "pd", "1", "ricemath knots", "", "", help};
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
#define UDF(name, id, shape, help) if (!register_udf(&module, "xll_" #name, "KNOTS." #id, help)) { ok = 0; }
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

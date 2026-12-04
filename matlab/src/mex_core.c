/* MEX gateway over the ricemath knots C library: ricemath_knots_mex(name, args...),
 * ('version'), ('functions'). The table of functions is generated. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_knots.h"

typedef struct { rm_knots_pd pd; rm_knots_braid br[2]; uint32_t u; size_t z[2]; } rmx_args;
typedef struct {
    rm_knots_laurent lau; rm_knots_poly2 p2; rm_knots_pd pd; rm_knots_braid br;
    int32_t i; uint64_t u[2]; size_t z[2];
    uint64_t *workspace; rm_knots_laurent *matrix; size_t capacity; size_t written;
} rmx_res;
typedef int32_t (*rmx_fn)(const rmx_args *a, rmx_res *r, rm_knots_error_detail *d);
typedef struct { const char *name; rmx_fn fn; const char *in; const char *out; } rmx_entry;
/* Scalar arguments (code u or z) in argument order; shape is the first array argument. */
typedef struct {
    const double *v[3]; size_t len[3]; char code[3]; size_t ns; const mxArray *shape; size_t count;
} rmx_scalars;

#include "ricemath_knots_mex_table.h"

#define RMX_COPY(dst, src, n) for (size_t k_ = 0; k_ < (n); k_++) { (dst)[k_] = (double)(src)[k_]; }

static void rmx_fail(const char *kind, const char *msg)
{
    char id[80];
    (void)snprintf(id, sizeof id, "ricemath:knots:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

/* Copy all caller-owned status fields before its stack storage expires. */
static mxArray *rmx_error(int32_t status, const rm_knots_error_detail *d)
{
    const char *names[] = {"code", "kind", "kind_name", "position", "set", "expected", "found",
                          "index", "expected_value", "found_value", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 12, names);
    const int32_t position = status / 256 - 1;
    const double values[] = {(double)status, (double)rm_knots_error_kind(status),
        (double)position, (double)d->set, (double)d->expected, (double)d->found,
        (double)d->index, d->expected_value, d->found_value};
    const char *keys[] = {"code", "kind", "position", "set", "expected", "found", "index",
                         "expected_value", "found_value"};
    for (size_t k = 0; k < 9; k++) { mxSetField(out, 0, keys[k], mxCreateDoubleScalar(values[k])); }
    mxSetField(out, 0, "kind_name", mxCreateString(rm_knots_error_kind_name(status)));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    return out;
}

static void rmx_failure(size_t count, mxArray *plhs[], int32_t status,
                        const rm_knots_error_detail *d)
{
    for (size_t k = 0; k < count; k++) { plhs[k] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    plhs[count] = rmx_error(status, d);
}

static int rmx_int(double x, double lo, double hi) { return x >= lo && x <= hi && x == floor(x); }
static int rmx_real(const mxArray *m) { return mxIsDouble(m) && !mxIsComplex(m) && !mxIsSparse(m); }

static const char *rmx_read_pd(const mxArray *m, rm_knots_pd *pd)
{
    const size_t rows = mxGetM(m);
    if (!rmx_real(m) || mxGetNumberOfDimensions(m) != 2) { return "pd must be a real double matrix"; }
    if (rows != 0 && mxGetN(m) != 4) { return "pd must have 4 columns"; }
    if (rows > (size_t)RM_KNOTS_MAX_CROSSINGS) { return "pd has more than 64 crossings"; }
    pd->count = (uint32_t)rows;
    for (size_t k = 0; k < rows * 4; k++) {
        if (!rmx_int(mxGetPr(m)[k], 0.0, 255.0)) { return "pd labels must be integers from 0 to 255"; }
        pd->crossings[k % rows][k / rows] = (uint8_t)mxGetPr(m)[k];
    }
    return NULL;
}

static const char *rmx_read_braid(const mxArray *m, rm_knots_braid *b)
{
    const mxArray *s = mxIsStruct(m) ? mxGetField(m, 0, "strands") : NULL;
    const mxArray *l = mxIsStruct(m) ? mxGetField(m, 0, "letters") : NULL;
    if (s == NULL || l == NULL || !rmx_real(s) || !rmx_real(l)) { return "braid needs real fields strands, letters"; }
    const size_t n = mxGetNumberOfElements(l);
    if (mxGetNumberOfDimensions(l) != 2 || (n != 0 && mxGetM(l) != 1 && mxGetN(l) != 1)) {
        return "letters must be a real vector";
    }
    if (mxGetNumberOfElements(s) != 1 || !rmx_int(mxGetScalar(s), 0.0, 255.0)) { return "strands must be an integer"; }
    if (n > (size_t)RM_KNOTS_MAX_LETTERS) { return "letters has more than 64 entries"; }
    for (size_t k = 0; k < n; k++) {
        if (!rmx_int(mxGetPr(l)[k], -127.0, 127.0)) { return "letters must be integers from -127 to 127"; }
        b->letters[k] = (int8_t)mxGetPr(l)[k];
    }
    b->strands = (uint32_t)mxGetScalar(s);
    b->len = (uint32_t)n;
    return NULL;
}

static const char *rmx_read_scalar(const mxArray *m, char code, rmx_scalars *s)
{
    const size_t n = mxGetNumberOfElements(m);
    if (!rmx_real(m)) { return "a scalar argument must be a real double array"; }
    for (size_t k = 0; k < n; k++) {
        if (!rmx_int(mxGetPr(m)[k], 0.0, code == 'u' ? 4294967295.0 : 9007199254740992.0)) {
            return "a scalar argument must be a non-negative integer";
        }
    }
    if (n != 1) {
        if (s->shape != NULL && s->count != n) { return "array arguments must have the same size"; }
        s->shape = m;
        s->count = n;
    }
    s->v[s->ns] = mxGetPr(m);
    s->len[s->ns] = n;
    s->code[s->ns++] = code;
    return NULL;
}

/* A struct of named column-major double matrices. */
static mxArray *rmx_struct(int nf, const char *const names[], const size_t rows[], const size_t cols[],
                           const double *const data[])
{
    const char *keys[3];
    for (int f = 0; f < nf; f++) { keys[f] = names[f]; }
    mxArray *st = mxCreateStructMatrix(1, 1, nf, keys);
    for (int f = 0; f < nf; f++) {
        mxArray *c = mxCreateDoubleMatrix((mwSize)rows[f], (mwSize)cols[f], mxREAL);
        (void)memcpy(mxGetPr(c), data[f], rows[f] * cols[f] * sizeof(double));
        mxSetField(st, 0, names[f], c);
    }
    return st;
}

/* Convert the fixed polynomial window with z as the MATLAB column index. */
static mxArray *rmx_poly2(const rmx_res *r)
{
    const char *const names[1] = {"coeffs"};
    const size_t rows[1] = {64};
    const size_t cols[1] = {32};
    double v[64 * 32];
    for (size_t col = 0; col < 32; col++) {
        for (size_t row = 0; row < 64; row++) { v[row + col * 64] = (double)r->p2.coeffs[row][col]; }
    }
    const double *const data[1] = {v};
    return rmx_struct(1, names, rows, cols, data);
}

static mxArray *rmx_pd(const rmx_res *r)
{
    const char *const names[3] = {"count", "crossings", "signs"};
    const size_t n = r->pd.count;
    const size_t rows[3] = {1, n, n};
    const size_t cols[3] = {1, 4, 1};
    const double count = (double)n;
    double v[RM_KNOTS_MAX_CROSSINGS * 4];
    double signs[RM_KNOTS_MAX_CROSSINGS];
    for (size_t col = 0; col < 4; col++) {
        for (size_t row = 0; row < n; row++) { v[row + col * n] = (double)r->pd.crossings[row][col]; }
    }
    RMX_COPY(signs, r->pd.signs, n)
    const double *const data[3] = {&count, v, signs};
    return rmx_struct(3, names, rows, cols, data);
}

/* The C buffer is row-major; expose its entries as a column of Laurent structs. */
static mxArray *rmx_matrix(const rmx_res *r)
{
    const char *names[3] = {"low", "len", "coeffs"};
    mxArray *out = mxCreateStructMatrix((mwSize)r->written, 1, 3, names);
    for (size_t k = 0; k < r->written; k++) {
        const rm_knots_laurent *p = &r->matrix[k];
        mxArray *coeffs = mxCreateDoubleMatrix((mwSize)p->len, 1, mxREAL);
        RMX_COPY(mxGetPr(coeffs), p->coeffs, p->len)
        mxSetField(out, (mwIndex)k, "low", mxCreateDoubleScalar((double)p->low));
        mxSetField(out, (mwIndex)k, "len", mxCreateDoubleScalar((double)p->len));
        mxSetField(out, (mwIndex)k, "coeffs", coeffs);
    }
    return out;
}

static mxArray *rmx_convert(char code, const rmx_res *r)
{
    if (code == 'M') { return rmx_matrix(r); }
    if (code == 'H') { return rmx_poly2(r); }
    if (code == 'P') { return rmx_pd(r); }
    const int laurent = code == 'L';
    const char *const names[3] = {laurent ? "low" : "strands", "len", laurent ? "coeffs" : "letters"};
    const size_t n = laurent ? r->lau.len : r->br.len;
    const double head[2] = {laurent ? (double)r->lau.low : (double)r->br.strands, (double)n};
    double v[RM_KNOTS_LAURENT_TERMS];
    const size_t rows[3] = {1, 1, n};
    const size_t cols[3] = {1, 1, 1};
    if (laurent) { RMX_COPY(v, r->lau.coeffs, n) }
    else { RMX_COPY(v, r->br.letters, n) }
    const double *const data[3] = {&head[0], &head[1], v};
    return rmx_struct(3, names, rows, cols, data);
}

/* Broadcast scalar inputs for one element. */
static rmx_args rmx_element(const rmx_args *a0, const rmx_scalars *s, size_t idx)
{
    rmx_args a = *a0;
    size_t zi = 0;
    for (size_t k = 0; k < s->ns; k++) {
        const double x = s->v[k][s->len[k] == 1 ? 0 : idx];
        if (s->code[k] == 'u') { a.u = (uint32_t)x; } else { a.z[zi++] = (size_t)x; }
    }
    return a;
}

/* Allocate caller buffers from the C API length rule, bounded for invalid braids. */
static void rmx_prepare(const rmx_entry *e, const rmx_args *a, rmx_res *r)
{
    if (strchr(e->out, 'M') == NULL) { return; }
    const size_t n = a->br[0].strands;
    r->capacity = n >= 2 && n <= (size_t)RM_KNOTS_MAX_STRANDS ? n * n : 1;
    r->matrix = mxCalloc(r->capacity, sizeof *r->matrix);
    /* docs/c-api.md: 33280 uint64_t words, distinct from all arguments. */
    r->workspace = mxCalloc(33280, sizeof *r->workspace);
}

static void rmx_discard(size_t count, mxArray *outs[])
{
    for (size_t k = 0; k < count; k++) {
        if (outs[k] != NULL) { mxDestroyArray(outs[k]); }
    }
}

static void rmx_conversion_error(const rmx_entry *e, size_t k, const char *reason, mxArray *plhs[])
{
    rm_knots_error_detail d;
    (void)memset(&d, 0, sizeof d);
    d.code = 1 + 256 * (int32_t)(k + 1);
    const char *field = "";
    if (e->in[k] == 'p') { field = "crossings"; }
    if (e->in[k] == 'b') { field = "letters"; }
    (void)snprintf(d.field, sizeof d.field, "%s", field);
    (void)snprintf(d.reason, sizeof d.reason, "%s", reason);
    rmx_failure(strlen(e->out), plhs, d.code, &d);
}

/* Numeric outputs get the shape of the first array argument; struct outputs need one element. */
static void rmx_run(const rmx_entry *e, const rmx_args *a0, const rmx_scalars *s, int nlhs, mxArray *plhs[])
{
    mxArray *outs[4] = {NULL, NULL, NULL, NULL};
    for (size_t k = 0; e->out[k] != '\0'; k++) {
        if (strchr("iuz", e->out[k]) == NULL) {
            if (s->count != 1) { rmx_fail("invalid_input", "a struct result needs scalar arguments"); }
        } else if (s->shape == NULL) {
            outs[k] = mxCreateDoubleScalar(0.0);
        } else {
            outs[k] = mxCreateNumericArray(mxGetNumberOfDimensions(s->shape), mxGetDimensions(s->shape),
                                           mxDOUBLE_CLASS, mxREAL);
        }
    }
    for (size_t idx = 0; idx < s->count; idx++) {
        const rmx_args a = rmx_element(a0, s, idx);
        rmx_res r;
        rm_knots_error_detail d;
        (void)memset(&r, 0, sizeof r);
        (void)memset(&d, 0, sizeof d);
        rmx_prepare(e, &a, &r);
        const int32_t st = e->fn(&a, &r, &d);
        mxFree(r.workspace);
        if (st != 0) {
            mxFree(r.matrix);
            rmx_discard(strlen(e->out), outs);
            rmx_failure(strlen(e->out), plhs, st, &d);
            return;
        }
        size_t nu = 0;
        size_t nz = 0;
        for (size_t k = 0; e->out[k] != '\0'; k++) {
            switch (e->out[k]) {
            case 'i': mxGetPr(outs[k])[idx] = (double)r.i; break;
            case 'u': mxGetPr(outs[k])[idx] = (double)r.u[nu++]; break;
            case 'z': mxGetPr(outs[k])[idx] = (double)r.z[nz++]; break;
            default: outs[k] = rmx_convert(e->out[k], &r); break;
            }
        }
        mxFree(r.matrix);
    }
    for (size_t k = 0; k < strlen(e->out); k++) { plhs[k] = outs[k]; }
    plhs[strlen(e->out)] = mxCreateDoubleMatrix(0, 0, mxREAL);
    (void)nlhs;
}

static void rmx_call(const char *name, int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    const rmx_entry *e = NULL;
    rmx_args a;
    rmx_scalars s;
    size_t nb = 0;
    for (size_t k = 0; k < sizeof rmx_table / sizeof rmx_table[0]; k++) {
        if (strcmp(rmx_table[k].name, name) == 0) { e = &rmx_table[k]; }
    }
    if (e == NULL) { rmx_fail("invalid_input", "unknown function name"); return; }
    if ((size_t)nrhs != strlen(e->in) + 1 || (size_t)nlhs != strlen(e->out) + 1) {
        rmx_fail("invalid_input", "wrong number of input or output arguments");
        return;
    }
    (void)memset(&a, 0, sizeof a);
    (void)memset(&s, 0, sizeof s);
    s.count = 1;
    for (size_t k = 0; e->in[k] != '\0'; k++) {
        const char *err = NULL;
        if (e->in[k] == 'p') { err = rmx_read_pd(prhs[k + 1], &a.pd); }
        else if (e->in[k] == 'b') { err = rmx_read_braid(prhs[k + 1], &a.br[nb++]); }
        else { err = rmx_read_scalar(prhs[k + 1], e->in[k], &s); }
        if (err != NULL) { rmx_conversion_error(e, k, err, plhs); return; }
    }
    rmx_run(e, &a, &s, nlhs, plhs);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char *name = (nrhs >= 1 && mxIsChar(prhs[0])) ? mxArrayToString(prhs[0]) : NULL;
    if (name == NULL) {
        rmx_fail("invalid_input", "the first argument must be a command or function name");
    } else if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_knots_version());
        if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    } else if (strcmp(name, "functions") == 0) {
        const size_t n = sizeof rmx_table / sizeof rmx_table[0];
        plhs[0] = mxCreateCellMatrix((mwSize)n, 1);
        for (size_t k = 0; k < n; k++) { mxSetCell(plhs[0], (mwIndex)k, mxCreateString(rmx_table[k].name)); }
    } else {
        rmx_call(name, nlhs, plhs, nrhs, prhs);
    }
    mxFree(name);
}

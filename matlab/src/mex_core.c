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

static int rmx_int(double x, double lo, double hi) { return x >= lo && x <= hi && x == floor(x); }
static int rmx_real(const mxArray *m) { return mxIsDouble(m) && !mxIsComplex(m); }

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
    mxArray *st = mxCreateStructMatrix(1, 1, nf, names);
    for (int f = 0; f < nf; f++) {
        mxArray *c = mxCreateDoubleMatrix((mwSize)rows[f], (mwSize)cols[f], mxREAL);
        (void)memcpy(mxGetPr(c), data[f], rows[f] * cols[f] * sizeof(double));
        mxSetField(st, 0, names[f], c);
    }
    return st;
}

/* Result converter: the code letter L, B, P or H of the table output picks the struct. */
static mxArray *rmx_convert(char code, const rmx_res *r)
{
    const char *const names[4][3] = {{"low", "len", "coeffs"}, {"strands", "len", "letters"},
                                     {"count", "crossings", "signs"}, {"coeffs", "", ""}};
    const size_t n = code == 'L' ? r->lau.len : code == 'B' ? r->br.len : r->pd.count;
    const int ispd = code == 'P';
    double head[2] = {code == 'L' ? (double)r->lau.low : (double)r->br.strands, (double)n};
    double v[64 * 32];
    double g[RM_KNOTS_MAX_CROSSINGS];
    if (code == 'H') {
        const size_t pr[1] = {64};
        const size_t pc[1] = {32};
        const double *const pdata[1] = {v};
        for (size_t k = 0; k < 64 * 32; k++) { v[k] = (double)r->p2.coeffs[k % 64][k / 64]; }
        return rmx_struct(1, names[3], pr, pc, pdata);
    }
    if (code == 'L') { RMX_COPY(v, r->lau.coeffs, n) }
    else if (code == 'B') { RMX_COPY(v, r->br.letters, n) }
    else {
        for (size_t k = 0; k < n * 4; k++) { v[k] = (double)r->pd.crossings[k % n][k / n]; }
        RMX_COPY(g, r->pd.signs, n)
    }
    const size_t rows[3] = {1, ispd ? n : 1, n};
    const size_t cols[3] = {1, ispd ? 4 : 1, 1};
    const double *const data[3] = {ispd ? &head[1] : &head[0], ispd ? v : &head[1], ispd ? g : v};
    return rmx_struct(3, names[code == 'L' ? 0 : code == 'B' ? 1 : 2], rows, cols, data);
}

static void rmx_store(const char *out, const rmx_res *r, size_t idx, mxArray *outs[])
{
    size_t nu = 0;
    size_t nz = 0;
    for (size_t k = 0; out[k] != '\0'; k++) {
        switch (out[k]) {
        case 'i': mxGetPr(outs[k])[idx] = (double)r->i; break;
        case 'u': mxGetPr(outs[k])[idx] = (double)r->u[nu++]; break;
        case 'z': mxGetPr(outs[k])[idx] = (double)r->z[nz++]; break;
        default: outs[k] = rmx_convert(out[k], r); break;
        }
    }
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
        rmx_args a = *a0;
        rmx_res r;
        rm_knots_error_detail d;
        size_t zi = 0;
        (void)memset(&r, 0, sizeof r);
        (void)memset(&d, 0, sizeof d);
        for (size_t k = 0; k < s->ns; k++) {
            const double x = s->v[k][s->len[k] == 1 ? 0 : idx];
            if (s->code[k] == 'u') { a.u = (uint32_t)x; } else { a.z[zi++] = (size_t)x; }
        }
        const int32_t st = e->fn(&a, &r, &d);
        if (st != 0) {
            char msg[320];
            (void)snprintf(msg, sizeof msg, "argument %d: %s", (int)(st / 256), d.reason);
            rmx_fail(rm_knots_error_kind_name(st), msg);
            return;
        }
        rmx_store(e->out, &r, idx, outs);
    }
    for (size_t k = 0; k < strlen(e->out) && (int)k < (nlhs > 1 ? nlhs : 1); k++) { plhs[k] = outs[k]; }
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
    if ((size_t)nrhs != strlen(e->in) + 1 || (size_t)nlhs > (strlen(e->out) > 1 ? strlen(e->out) : 1)) {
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
        if (err != NULL) { rmx_fail("invalid_input", err); return; }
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
    } else if (strcmp(name, "functions") == 0) {
        const size_t n = sizeof rmx_table / sizeof rmx_table[0];
        plhs[0] = mxCreateCellMatrix((mwSize)n, 1);
        for (size_t k = 0; k < n; k++) { mxSetCell(plhs[0], (mwIndex)k, mxCreateString(rmx_table[k].name)); }
    } else {
        rmx_call(name, nlhs, plhs, nrhs, prhs);
    }
    mxFree(name);
}

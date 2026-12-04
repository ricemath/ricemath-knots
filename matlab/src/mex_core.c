/* MEX gateway over the ricemath knots C library. One translation unit.
 * Calls: ricemath_knots_mex(name, args...), ricemath_knots_mex('version'),
 * ricemath_knots_mex('functions'). The table of functions is generated. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_knots.h"

typedef struct {
    rm_knots_pd pd;
    rm_knots_braid br[2];
    uint32_t u;
    size_t z[2];
} rmx_args;

typedef struct {
    rm_knots_laurent lau;
    rm_knots_poly2 p2;
    rm_knots_pd pd;
    rm_knots_braid br;
    int32_t i;
    uint64_t u[2];
    size_t z[2];
} rmx_res;

typedef int32_t (*rmx_fn)(const rmx_args *a, rmx_res *r, rm_knots_error_detail *d);
typedef struct {
    const char *name;
    rmx_fn fn;
    const char *in;
    const char *out;
} rmx_entry;

/* Scalar arguments (code u or z): values, lengths and codes in argument order. */
typedef struct {
    const double *v[3];
    size_t len[3];
    char code[3];
    size_t ns;
    const mxArray *shape;
    size_t count;
} rmx_scalars;

#include "ricemath_knots_mex_table.h"

static void rmx_fail(const char *kind, const char *msg)
{
    char id[80];
    (void)snprintf(id, sizeof id, "ricemath:knots:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

static void rmx_status_error(int32_t st, const rm_knots_error_detail *d)
{
    char msg[320];
    (void)snprintf(msg, sizeof msg, "argument %d: %s", (int)(st / 256), d->reason);
    rmx_fail(rm_knots_error_kind_name(st), msg);
}

static int rmx_is_int(double x, double lo, double hi)
{
    return x >= lo && x <= hi && x == floor(x);
}

static int rmx_is_real(const mxArray *m)
{
    return mxIsDouble(m) && !mxIsComplex(m);
}

static const char *rmx_read_pd(const mxArray *m, rm_knots_pd *pd)
{
    if (!rmx_is_real(m) || mxGetNumberOfDimensions(m) != 2) {
        return "pd must be a real double matrix";
    }
    const size_t rows = mxGetM(m);
    if (rows != 0 && mxGetN(m) != 4) {
        return "pd must have 4 columns";
    }
    if (rows > (size_t)RM_KNOTS_MAX_CROSSINGS) {
        return "pd has more than 64 crossings";
    }
    const double *v = mxGetPr(m);
    pd->count = (uint32_t)rows;
    for (size_t r = 0; r < rows; r++) {
        for (size_t c = 0; c < 4; c++) {
            if (!rmx_is_int(v[c * rows + r], 0.0, 255.0)) {
                return "pd labels must be integers from 0 to 255";
            }
            pd->crossings[r][c] = (uint8_t)v[c * rows + r];
        }
    }
    return NULL;
}

static const char *rmx_read_braid(const mxArray *m, rm_knots_braid *b)
{
    if (!mxIsStruct(m)) {
        return "braid must be a struct with the fields strands and letters";
    }
    const mxArray *s = mxGetField(m, 0, "strands");
    const mxArray *l = mxGetField(m, 0, "letters");
    if (s == NULL || l == NULL || !rmx_is_real(s) || !rmx_is_real(l)) {
        return "braid needs real double fields strands and letters";
    }
    const size_t n = mxGetNumberOfElements(l);
    if (mxGetNumberOfElements(s) != 1 || !rmx_is_int(mxGetScalar(s), 0.0, 255.0)) {
        return "strands must be an integer scalar";
    }
    if (n > (size_t)RM_KNOTS_MAX_LETTERS) {
        return "letters has more than 64 entries";
    }
    const double *v = mxGetPr(l);
    for (size_t k = 0; k < n; k++) {
        if (!rmx_is_int(v[k], -127.0, 127.0)) {
            return "letters must be integers from -127 to 127";
        }
        b->letters[k] = (int8_t)v[k];
    }
    b->strands = (uint32_t)mxGetScalar(s);
    b->len = (uint32_t)n;
    return NULL;
}

static const char *rmx_read_scalar(const mxArray *m, char code, rmx_scalars *s)
{
    const double top = code == 'u' ? 4294967295.0 : 9007199254740992.0;
    if (!rmx_is_real(m)) {
        return "a scalar argument must be a real double array";
    }
    const size_t n = mxGetNumberOfElements(m);
    const double *v = mxGetPr(m);
    for (size_t k = 0; k < n; k++) {
        if (!rmx_is_int(v[k], 0.0, top)) {
            return "a scalar argument must be a non-negative integer";
        }
    }
    if (n != 1) {
        if (s->shape != NULL && s->count != n) {
            return "array arguments must have the same size";
        }
        s->shape = m;
        s->count = n;
    }
    s->v[s->ns] = v;
    s->len[s->ns] = n;
    s->code[s->ns] = code;
    s->ns++;
    return NULL;
}

static const char *rmx_parse(const rmx_entry *e, const mxArray *prhs[], rmx_args *a, rmx_scalars *s)
{
    size_t nb = 0;
    for (size_t k = 0; e->in[k] != '\0'; k++) {
        const char *err = NULL;
        if (e->in[k] == 'p') {
            err = rmx_read_pd(prhs[k + 1], &a->pd);
        } else if (e->in[k] == 'b') {
            err = rmx_read_braid(prhs[k + 1], &a->br[nb]);
            nb++;
        } else {
            err = rmx_read_scalar(prhs[k + 1], e->in[k], s);
        }
        if (err != NULL) {
            return err;
        }
    }
    return NULL;
}

static void rmx_apply(const rmx_scalars *s, size_t idx, rmx_args *a)
{
    size_t zi = 0;
    for (size_t k = 0; k < s->ns; k++) {
        const double x = s->v[k][s->len[k] == 1 ? 0 : idx];
        if (s->code[k] == 'u') {
            a->u = (uint32_t)x;
        } else {
            a->z[zi] = (size_t)x;
            zi++;
        }
    }
}

/* A struct of two scalar fields and one column vector, the vector taken from doubles. */
static mxArray *rmx_vec_struct(const char *const names[3], double f0, double f1, const double *v,
                               size_t n)
{
    mxArray *st = mxCreateStructMatrix(1, 1, 3, names);
    mxArray *c = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    for (size_t k = 0; k < n; k++) {
        mxGetPr(c)[k] = v[k];
    }
    mxSetField(st, 0, names[0], mxCreateDoubleScalar(f0));
    mxSetField(st, 0, names[1], mxCreateDoubleScalar(f1));
    mxSetField(st, 0, names[2], c);
    return st;
}

static mxArray *rmx_laurent(const rm_knots_laurent *p)
{
    const char *const names[3] = {"low", "len", "coeffs"};
    double v[128];
    for (size_t k = 0; k < p->len; k++) {
        v[k] = (double)p->coeffs[k];
    }
    return rmx_vec_struct(names, (double)p->low, (double)p->len, v, p->len);
}

static mxArray *rmx_braid(const rm_knots_braid *b)
{
    const char *const names[3] = {"strands", "len", "letters"};
    double v[RM_KNOTS_MAX_LETTERS];
    for (size_t k = 0; k < b->len; k++) {
        v[k] = (double)b->letters[k];
    }
    return rmx_vec_struct(names, (double)b->strands, (double)b->len, v, b->len);
}

static mxArray *rmx_poly2(const rm_knots_poly2 *p)
{
    const char *names[] = {"coeffs"};
    mxArray *st = mxCreateStructMatrix(1, 1, 1, names);
    mxArray *c = mxCreateDoubleMatrix(64, 32, mxREAL);
    for (size_t a = 0; a < 64; a++) {
        for (size_t b = 0; b < 32; b++) {
            mxGetPr(c)[b * 64 + a] = (double)p->coeffs[a][b];
        }
    }
    mxSetField(st, 0, "coeffs", c);
    return st;
}

static mxArray *rmx_pd(const rm_knots_pd *p)
{
    const char *names[] = {"count", "crossings", "signs"};
    const size_t n = p->count;
    mxArray *st = mxCreateStructMatrix(1, 1, 3, names);
    mxArray *c = mxCreateDoubleMatrix((mwSize)n, 4, mxREAL);
    mxArray *g = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    for (size_t r = 0; r < n; r++) {
        for (size_t k = 0; k < 4; k++) {
            mxGetPr(c)[k * n + r] = (double)p->crossings[r][k];
        }
        mxGetPr(g)[r] = (double)p->signs[r];
    }
    mxSetField(st, 0, "count", mxCreateDoubleScalar((double)n));
    mxSetField(st, 0, "crossings", c);
    mxSetField(st, 0, "signs", g);
    return st;
}

static void rmx_store(const char *out, const rmx_res *r, size_t idx, mxArray *outs[])
{
    size_t nu = 0;
    size_t nz = 0;
    for (size_t k = 0; out[k] != '\0'; k++) {
        if (out[k] == 'i') {
            mxGetPr(outs[k])[idx] = (double)r->i;
        } else if (out[k] == 'u') {
            mxGetPr(outs[k])[idx] = (double)r->u[nu++];
        } else if (out[k] == 'z') {
            mxGetPr(outs[k])[idx] = (double)r->z[nz++];
        } else if (out[k] == 'L') {
            outs[k] = rmx_laurent(&r->lau);
        } else if (out[k] == 'H') {
            outs[k] = rmx_poly2(&r->p2);
        } else if (out[k] == 'P') {
            outs[k] = rmx_pd(&r->pd);
        } else {
            outs[k] = rmx_braid(&r->br);
        }
    }
}

/* Numeric outputs get the shape of the first array argument; struct outputs need one element. */
static const char *rmx_alloc(const char *out, const rmx_scalars *s, mxArray *outs[])
{
    for (size_t k = 0; out[k] != '\0'; k++) {
        if (strchr("iuz", out[k]) == NULL) {
            outs[k] = NULL;
            if (s->count != 1) {
                return "a struct result needs scalar arguments";
            }
        } else if (s->shape == NULL) {
            outs[k] = mxCreateDoubleScalar(0.0);
        } else {
            outs[k] = mxCreateNumericArray(mxGetNumberOfDimensions(s->shape),
                                           mxGetDimensions(s->shape), mxDOUBLE_CLASS, mxREAL);
        }
    }
    return NULL;
}

static void rmx_run(const rmx_entry *e, const rmx_args *a0, const rmx_scalars *s, int nlhs,
                    mxArray *plhs[])
{
    mxArray *outs[4] = {NULL, NULL, NULL, NULL};
    const char *err = rmx_alloc(e->out, s, outs);
    if (err != NULL) {
        rmx_fail("invalid_input", err);
        return;
    }
    for (size_t idx = 0; idx < s->count; idx++) {
        rmx_args a = *a0;
        rmx_res r;
        rm_knots_error_detail d;
        memset(&r, 0, sizeof r);
        memset(&d, 0, sizeof d);
        rmx_apply(s, idx, &a);
        const int32_t st = e->fn(&a, &r, &d);
        if (st != 0) {
            rmx_status_error(st, &d);
            return;
        }
        rmx_store(e->out, &r, idx, outs);
    }
    for (size_t k = 0; k < strlen(e->out) && (int)k < (nlhs > 1 ? nlhs : 1); k++) {
        plhs[k] = outs[k];
    }
}

static const rmx_entry *rmx_find(const char *name)
{
    for (size_t k = 0; k < sizeof rmx_table / sizeof rmx_table[0]; k++) {
        if (strcmp(rmx_table[k].name, name) == 0) {
            return &rmx_table[k];
        }
    }
    return NULL;
}

static void rmx_call(const char *name, int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    const rmx_entry *e = rmx_find(name);
    if (e == NULL) {
        rmx_fail("invalid_input", "unknown function name");
        return;
    }
    if ((size_t)nrhs != strlen(e->in) + 1 || (size_t)nlhs > (strlen(e->out) > 1 ? strlen(e->out) : 1)) {
        rmx_fail("invalid_input", "wrong number of input or output arguments");
        return;
    }
    rmx_args a;
    rmx_scalars s;
    memset(&a, 0, sizeof a);
    memset(&s, 0, sizeof s);
    s.count = 1;
    const char *err = rmx_parse(e, prhs, &a, &s);
    if (err != NULL) {
        rmx_fail("invalid_input", err);
        return;
    }
    rmx_run(e, &a, &s, nlhs, plhs);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        rmx_fail("invalid_input", "the first argument must be a command or function name");
        return;
    }
    char *name = mxArrayToString(prhs[0]);
    if (name == NULL) {
        rmx_fail("invalid_input", "the first argument must be a character row vector");
    } else if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_knots_version());
    } else if (strcmp(name, "functions") == 0) {
        const size_t n = sizeof rmx_table / sizeof rmx_table[0];
        plhs[0] = mxCreateCellMatrix((mwSize)n, 1);
        for (size_t k = 0; k < n; k++) {
            mxSetCell(plhs[0], (mwIndex)k, mxCreateString(rmx_table[k].name));
        }
    } else {
        rmx_call(name, nlhs, plhs, nrhs, prhs);
    }
    mxFree(name);
}

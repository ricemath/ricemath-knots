/* Registration of the .Call entry points. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>

SEXP rmk_version(void);
SEXP rmk_pd_laurent(SEXP pd, SEXP which);
SEXP rmk_pd_int(SEXP pd, SEXP which);
SEXP rmk_pd_size(SEXP pd, SEXP which);
SEXP rmk_determinant(SEXP pd);
SEXP rmk_homfly(SEXP pd);
SEXP rmk_linking(SEXP pd, SEXP i, SEXP j);
SEXP rmk_mirror(SEXP pd);
SEXP rmk_remove_kinks(SEXP pd);
SEXP rmk_fox(SEXP pd, SEXP n, SEXP which);
SEXP rmk_braid_braid(SEXP b, SEXP which);
SEXP rmk_braid_int(SEXP b, SEXP which);
SEXP rmk_braid2_int(SEXP a, SEXP b, SEXP which);
SEXP rmk_closure(SEXP b);
SEXP rmk_burau(SEXP b);

static const R_CallMethodDef calls[] = {
    {"rmk_version", (DL_FUNC)&rmk_version, 0},
    {"rmk_pd_laurent", (DL_FUNC)&rmk_pd_laurent, 2},
    {"rmk_pd_int", (DL_FUNC)&rmk_pd_int, 2},
    {"rmk_pd_size", (DL_FUNC)&rmk_pd_size, 2},
    {"rmk_determinant", (DL_FUNC)&rmk_determinant, 1},
    {"rmk_homfly", (DL_FUNC)&rmk_homfly, 1},
    {"rmk_linking", (DL_FUNC)&rmk_linking, 3},
    {"rmk_mirror", (DL_FUNC)&rmk_mirror, 1},
    {"rmk_remove_kinks", (DL_FUNC)&rmk_remove_kinks, 1},
    {"rmk_fox", (DL_FUNC)&rmk_fox, 3},
    {"rmk_braid_braid", (DL_FUNC)&rmk_braid_braid, 2},
    {"rmk_braid_int", (DL_FUNC)&rmk_braid_int, 2},
    {"rmk_braid2_int", (DL_FUNC)&rmk_braid2_int, 3},
    {"rmk_closure", (DL_FUNC)&rmk_closure, 1},
    {"rmk_burau", (DL_FUNC)&rmk_burau, 1},
    {NULL, NULL, 0}};

void R_init_ricemathknots(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}

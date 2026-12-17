/* .Call wrappers of the C library (capi/include/ricemath_knots.h).
 * Each wrapper returns its value, or a list of class "rmk_failure" when the C status is not zero.
 * The R code turns that list into an R error. Bad argument shapes raise an R error here. */
#include <R.h>
#include <Rinternals.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_knots.h"

static SEXP failure(int32_t status, const rm_knots_error_detail *d) {
  const char *names[] = {"status", "kind", "field", "reason", ""};
  SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(status));
  SET_VECTOR_ELT(out, 1, Rf_mkString(rm_knots_error_kind_name(status)));
  SET_VECTOR_ELT(out, 2, Rf_mkString(d->field));
  SET_VECTOR_ELT(out, 3, Rf_mkString(d->reason));
  SEXP cls = PROTECT(Rf_mkString("rmk_failure"));
  Rf_setAttrib(out, R_ClassSymbol, cls);
  UNPROTECT(2);
  return out;
}

static void init_detail(rm_knots_error_detail *d) { memset(d, 0, sizeof *d); }

static int int_arg(SEXP x, const char *name, int lo, int hi) {
  if ((TYPEOF(x) != INTSXP && TYPEOF(x) != REALSXP) || Rf_length(x) != 1) {
    Rf_error("%s must be one number", name);
  }
  double v = Rf_asReal(x);
  if (v != v || v < lo || v > hi || v != (double)(long long)v) {
    Rf_error("%s must be a whole number from %d to %d", name, lo, hi);
  }
  return (int)v;
}

static void get_pd(SEXP m, rm_knots_pd *pd) {
  memset(pd, 0, sizeof *pd);
  if (m == R_NilValue) return;
  if ((TYPEOF(m) != INTSXP && TYPEOF(m) != REALSXP) || !Rf_isMatrix(m)) {
    Rf_error("pd must be an integer matrix with 4 columns");
  }
  int n = Rf_nrows(m);
  if (Rf_ncols(m) != 4) Rf_error("pd must be an integer matrix with 4 columns");
  if (n > RM_KNOTS_MAX_CROSSINGS) Rf_error("pd has more than %d crossings", RM_KNOTS_MAX_CROSSINGS);
  pd->count = (uint32_t)n;
  for (int r = 0; r < n; r++) {
    for (int c = 0; c < 4; c++) {
      double v = TYPEOF(m) == INTSXP ? (double)INTEGER(m)[r + (R_xlen_t)c * n]
                                     : REAL(m)[r + (R_xlen_t)c * n];
      if (v != v || v < 0 || v > 255 || v != (double)(int)v) {
        Rf_error("pd labels must be whole numbers from 0 to 255");
      }
      pd->crossings[r][c] = (uint8_t)v;
    }
  }
}

static void get_braid(SEXP b, rm_knots_braid *out) {
  memset(out, 0, sizeof *out);
  if (TYPEOF(b) != VECSXP || Rf_length(b) != 2) Rf_error("braid must be made by braid_word()");
  SEXP letters = VECTOR_ELT(b, 1);
  out->strands = (uint32_t)int_arg(VECTOR_ELT(b, 0), "strands", 0, 1000);
  if (TYPEOF(letters) != INTSXP && TYPEOF(letters) != REALSXP) Rf_error("letters must be numbers");
  int n = Rf_length(letters);
  if (n > RM_KNOTS_MAX_LETTERS) Rf_error("a braid has at most %d letters", RM_KNOTS_MAX_LETTERS);
  out->len = (uint32_t)n;
  for (int i = 0; i < n; i++) {
    double v = TYPEOF(letters) == INTSXP ? (double)INTEGER(letters)[i] : REAL(letters)[i];
    if (v != v || v < -127 || v > 127 || v != (double)(int)v) {
      Rf_error("braid letters must be whole numbers from -127 to 127");
    }
    out->letters[i] = (int8_t)v;
  }
}

static SEXP laurent_value(const rm_knots_laurent *p) {
  const char *names[] = {"low", "coeffs", ""};
  SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(p->low));
  SEXP c = PROTECT(Rf_allocVector(REALSXP, p->len));
  for (uint32_t i = 0; i < p->len && i < RM_KNOTS_LAURENT_TERMS; i++) REAL(c)[i] = (double)p->coeffs[i];
  SET_VECTOR_ELT(out, 1, c);
  UNPROTECT(2);
  return out;
}

static SEXP pd_value(const rm_knots_pd *pd) {
  const char *names[] = {"crossings", "signs", ""};
  int n = (int)pd->count;
  SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
  SEXP m = PROTECT(Rf_allocMatrix(INTSXP, n, 4));
  SEXP s = PROTECT(Rf_allocVector(INTSXP, n));
  for (int r = 0; r < n; r++) {
    for (int c = 0; c < 4; c++) INTEGER(m)[r + (R_xlen_t)c * n] = pd->crossings[r][c];
    INTEGER(s)[r] = pd->signs[r];
  }
  SET_VECTOR_ELT(out, 0, m);
  SET_VECTOR_ELT(out, 1, s);
  UNPROTECT(3);
  return out;
}

static SEXP braid_value(const rm_knots_braid *b) {
  const char *names[] = {"strands", "letters", ""};
  SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger((int)b->strands));
  SEXP l = PROTECT(Rf_allocVector(INTSXP, b->len));
  for (uint32_t i = 0; i < b->len; i++) INTEGER(l)[i] = b->letters[i];
  SET_VECTOR_ELT(out, 1, l);
  UNPROTECT(2);
  return out;
}

SEXP rmk_version(void) { return Rf_mkString(rm_knots_version()); }

SEXP rmk_pd_laurent(SEXP pdx, SEXP which) {
  rm_knots_pd pd;
  rm_knots_laurent out;
  rm_knots_error_detail d;
  get_pd(pdx, &pd);
  init_detail(&d);
  int w = int_arg(which, "which", 0, 3);
  int32_t st = w == 0   ? rm_knots_alexander_polynomial(&pd, &out, &d)
               : w == 1 ? rm_knots_conway_polynomial(&pd, &out, &d)
               : w == 2 ? rm_knots_kauffman_bracket(&pd, &out, &d)
                        : rm_knots_jones_polynomial(&pd, &out, &d);
  return st == 0 ? laurent_value(&out) : failure(st, &d);
}

SEXP rmk_pd_int(SEXP pdx, SEXP which) {
  rm_knots_pd pd;
  rm_knots_error_detail d;
  int32_t out = 0;
  get_pd(pdx, &pd);
  init_detail(&d);
  int w = int_arg(which, "which", 0, 5);
  int32_t st = w == 0   ? rm_knots_is_tricolorable(&pd, &out, &d)
               : w == 1 ? rm_knots_writhe(&pd, &out, &d)
               : w == 2 ? rm_knots_is_alternating(&pd, &out, &d)
               : w == 3 ? rm_knots_arf_invariant(&pd, &out, &d)
               : w == 4 ? rm_knots_is_plus_adequate(&pd, &out, &d)
                        : rm_knots_is_minus_adequate(&pd, &out, &d);
  return st == 0 ? Rf_ScalarInteger(out) : failure(st, &d);
}

SEXP rmk_pd_size(SEXP pdx, SEXP which) {
  rm_knots_pd pd;
  rm_knots_error_detail d;
  size_t out = 0;
  get_pd(pdx, &pd);
  init_detail(&d);
  int w = int_arg(which, "which", 0, 5);
  int32_t st = w == 0   ? rm_knots_component_count(&pd, &out, &d)
               : w == 1 ? rm_knots_seifert_circle_count(&pd, &out, &d)
               : w == 2 ? rm_knots_all_a_state_circles(&pd, &out, &d)
               : w == 3 ? rm_knots_all_b_state_circles(&pd, &out, &d)
               : w == 4 ? rm_knots_braid_index_lower_bound(&pd, &out, &d)
                        : rm_knots_kink_count(&pd, &out, &d);
  return st == 0 ? Rf_ScalarReal((double)out) : failure(st, &d);
}

SEXP rmk_determinant(SEXP pdx) {
  rm_knots_pd pd;
  rm_knots_error_detail d;
  uint64_t out = 0;
  get_pd(pdx, &pd);
  init_detail(&d);
  int32_t st = rm_knots_knot_determinant(&pd, &out, &d);
  return st == 0 ? Rf_ScalarReal((double)out) : failure(st, &d);
}

SEXP rmk_homfly(SEXP pdx) {
  rm_knots_pd pd;
  rm_knots_error_detail d;
  static rm_knots_poly2 out;
  get_pd(pdx, &pd);
  init_detail(&d);
  int32_t st = rm_knots_homfly_polynomial(&pd, &out, &d);
  if (st != 0) return failure(st, &d);
  const int rows = RM_KNOTS_POLY2_V_MAX - RM_KNOTS_POLY2_V_MIN + 1;
  const int cols = RM_KNOTS_POLY2_Z_MAX - RM_KNOTS_POLY2_Z_MIN + 1;
  SEXP m = PROTECT(Rf_allocMatrix(REALSXP, rows, cols));
  for (int a = 0; a < rows; a++) {
    for (int b = 0; b < cols; b++) REAL(m)[a + (R_xlen_t)b * rows] = (double)out.coeffs[a][b];
  }
  const char *names[] = {"v_min", "z_min", "coeffs", ""};
  SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(RM_KNOTS_POLY2_V_MIN));
  SET_VECTOR_ELT(res, 1, Rf_ScalarInteger(RM_KNOTS_POLY2_Z_MIN));
  SET_VECTOR_ELT(res, 2, m);
  UNPROTECT(2);
  return res;
}

SEXP rmk_linking(SEXP pdx, SEXP i, SEXP j) {
  rm_knots_pd pd;
  rm_knots_error_detail d;
  int32_t out = 0;
  get_pd(pdx, &pd);
  init_detail(&d);
  size_t a = (size_t)int_arg(i, "i", 0, 1000000);
  size_t b = (size_t)int_arg(j, "j", 0, 1000000);
  int32_t st = rm_knots_linking_number(&pd, a, b, &out, &d);
  return st == 0 ? Rf_ScalarInteger(out) : failure(st, &d);
}

SEXP rmk_mirror(SEXP pdx) {
  rm_knots_pd pd, out;
  rm_knots_error_detail d;
  get_pd(pdx, &pd);
  memset(&out, 0, sizeof out);
  init_detail(&d);
  int32_t st = rm_knots_mirror(&pd, &out, &d);
  return st == 0 ? pd_value(&out) : failure(st, &d);
}

SEXP rmk_remove_kinks(SEXP pdx) {
  rm_knots_pd pd, out;
  rm_knots_error_detail d;
  size_t circles = 0;
  get_pd(pdx, &pd);
  memset(&out, 0, sizeof out);
  init_detail(&d);
  int32_t st = rm_knots_remove_kinks(&pd, &out, &circles, &d);
  if (st != 0) return failure(st, &d);
  const char *names[] = {"pd", "circles", ""};
  SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(res, 0, pd_value(&out));
  SET_VECTOR_ELT(res, 1, Rf_ScalarReal((double)circles));
  UNPROTECT(1);
  return res;
}

/* which: 0 count modulo prime p, 1 count modulo n, 2 colorable modulo n. A count is a decimal string. */
SEXP rmk_fox(SEXP pdx, SEXP n, SEXP which) {
  rm_knots_pd pd;
  rm_knots_error_detail d;
  uint64_t lo = 0, hi = 0;
  int32_t flag = 0;
  get_pd(pdx, &pd);
  init_detail(&d);
  uint32_t m = (uint32_t)int_arg(n, "n", 0, 2147483647);
  int w = int_arg(which, "which", 0, 2);
  int32_t st = w == 0   ? rm_knots_fox_coloring_count(&pd, m, &lo, &hi, &d)
               : w == 1 ? rm_knots_fox_coloring_count_mod(&pd, m, &lo, &hi, &d)
                        : rm_knots_is_fox_colorable(&pd, m, &flag, &d);
  if (st != 0) return failure(st, &d);
  if (w == 2) return Rf_ScalarInteger(flag);
  unsigned __int128 v = ((unsigned __int128)hi << 64) | lo;
  char buf[48];
  int pos = (int)sizeof buf - 1;
  buf[pos] = '\0';
  do {
    buf[--pos] = (char)('0' + (int)(v % 10));
    v /= 10;
  } while (v != 0);
  return Rf_mkString(buf + pos);
}

SEXP rmk_braid_braid(SEXP bx, SEXP which) {
  rm_knots_braid b, out;
  rm_knots_error_detail d;
  get_braid(bx, &b);
  memset(&out, 0, sizeof out);
  init_detail(&d);
  (void)int_arg(which, "which", 0, 0);
  int32_t st = rm_knots_handle_reduce(&b, &out, &d);
  return st == 0 ? braid_value(&out) : failure(st, &d);
}

/* which: 0 is_trivial_braid, 1 exponent_sum. */
SEXP rmk_braid_int(SEXP bx, SEXP which) {
  rm_knots_braid b;
  rm_knots_error_detail d;
  int32_t out = 0;
  get_braid(bx, &b);
  init_detail(&d);
  int w = int_arg(which, "which", 0, 1);
  int32_t st = w == 0 ? rm_knots_is_trivial_braid(&b, &out, &d) : rm_knots_exponent_sum(&b, &out, &d);
  return st == 0 ? Rf_ScalarInteger(out) : failure(st, &d);
}

/* which: 0 braids_equal, 1 sigma_compare. */
SEXP rmk_braid2_int(SEXP ax, SEXP bx, SEXP which) {
  rm_knots_braid a, b;
  rm_knots_error_detail d;
  int32_t out = 0;
  get_braid(ax, &a);
  get_braid(bx, &b);
  init_detail(&d);
  int w = int_arg(which, "which", 0, 1);
  int32_t st = w == 0 ? rm_knots_braids_equal(&a, &b, &out, &d) : rm_knots_sigma_compare(&a, &b, &out, &d);
  return st == 0 ? Rf_ScalarInteger(out) : failure(st, &d);
}

SEXP rmk_closure(SEXP bx) {
  rm_knots_braid b;
  rm_knots_pd out;
  rm_knots_error_detail d;
  get_braid(bx, &b);
  memset(&out, 0, sizeof out);
  init_detail(&d);
  int32_t st = rm_knots_braid_closure(&b, &out, &d);
  return st == 0 ? pd_value(&out) : failure(st, &d);
}

/* The result is a list of strands * strands polynomials, row by row. */
SEXP rmk_burau(SEXP bx) {
  rm_knots_braid b;
  rm_knots_error_detail d;
  size_t written = 0;
  enum { CAPACITY = 256, WORDS = 33280 };
  uint64_t *work = (uint64_t *)R_alloc(WORDS, sizeof(uint64_t));
  rm_knots_laurent *out = (rm_knots_laurent *)R_alloc(CAPACITY, sizeof(rm_knots_laurent));
  get_braid(bx, &b);
  init_detail(&d);
  int32_t st = rm_knots_burau_matrix(&b, work, CAPACITY, out, &written, &d);
  if (st != 0) return failure(st, &d);
  SEXP res = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)written));
  for (size_t i = 0; i < written; i++) SET_VECTOR_ELT(res, (R_xlen_t)i, laurent_value(&out[i]));
  UNPROTECT(1);
  return res;
}

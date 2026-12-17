#' Knot and braid invariants
#'
#' A diagram is a PD code: an integer matrix with one row per crossing and 4 columns.
#' A braid is made by `braid_word()`. Polynomials are lists with `low` (the lowest exponent)
#' and `coeffs` (the coefficients from there up). Each function stops with an error of class
#' `ricemath_knots_error` when the C library rejects the input.
#'
#' @name ricemathknots
#' @useDynLib ricemathknots, .registration = TRUE
NULL

# Turn a failure list of the C code into an R error. Other values pass through.
.check <- function(res) {
  # An input check of the wrapper code raises the same error class as the C library.
  res <- tryCatch(res, error = function(e) {
    if (inherits(e, "ricemath_knots_error")) stop(e)
    .reject("input", conditionMessage(e))
  })
  if (inherits(res, "rmk_failure")) {
    msg <- sprintf("%s (%s)%s", res$reason, res$kind,
                   if (nzchar(res$field)) sprintf(": %s", res$field) else "")
    stop(structure(
      class = c("ricemath_knots_error", "error", "condition"),
      list(message = msg, call = sys.call(-1), status = res$status, kind = res$kind,
           field = res$field, reason = res$reason)
    ))
  }
  res
}

# An input the wrapper rejects before the C call, with the same error class as the C library.
.reject <- function(field, reason) {
  stop(structure(
    class = c("ricemath_knots_error", "error", "condition"),
    list(message = sprintf("%s (invalid_input): %s", reason, field), call = sys.call(-1), status = 1L,
         kind = "invalid_input", field = field, reason = reason)
  ))
}

# Reject a braid longer than the C library accepts, with the library error class.
.bw <- function(b) {
  if (is.list(b) && length(b$letters) > 64L) .reject("letters", "a braid has at most 64 letters")
  b
}

.pd <- function(x) {
  if (is.list(x) && !is.null(x$crossings)) x <- x$crossings
  if (is.null(x) || (is.atomic(x) && length(x) == 0L)) return(matrix(integer(0), 0L, 4L))
  if (!is.matrix(x)) stop("pd must be a matrix with 4 columns", call. = FALSE)
  if (nrow(x) > 64L) .reject("crossings", "pd has more than 64 crossings")
  x
}

#' @export
pd_code <- function(...) {
  rows <- list(...)
  if (length(rows) == 0L) return(matrix(integer(0), 0L, 4L))
  m <- do.call(rbind, lapply(rows, as.integer))
  if (ncol(m) != 4L) stop("each crossing needs 4 labels", call. = FALSE)
  dimnames(m) <- NULL
  m
}

#' @export
braid_word <- function(strands, letters = integer(0)) {
  list(strands = as.integer(strands), letters = as.integer(letters))
}

#' @export
knots_version <- function() .Call(rmk_version)

.laurent <- function(pd, which) .check(.Call(rmk_pd_laurent, .pd(pd), which))
.flag <- function(pd, which) as.logical(.check(.Call(rmk_pd_int, .pd(pd), which)))
.size <- function(pd, which) .check(.Call(rmk_pd_size, .pd(pd), which))

#' @export
alexander_polynomial <- function(pd) .laurent(pd, 0L)
#' @export
conway_polynomial <- function(pd) .laurent(pd, 1L)
#' @export
kauffman_bracket <- function(pd) .laurent(pd, 2L)
#' @export
jones_polynomial <- function(pd) .laurent(pd, 3L)
#' @export
knot_determinant <- function(pd) .check(.Call(rmk_determinant, .pd(pd)))
#' @export
homfly_polynomial <- function(pd) .check(.Call(rmk_homfly, .pd(pd)))
#' @export
is_tricolorable <- function(pd) .flag(pd, 0L)
#' @export
writhe <- function(pd) as.integer(.check(.Call(rmk_pd_int, .pd(pd), 1L)))
#' @export
is_alternating <- function(pd) .flag(pd, 2L)
#' @export
arf_invariant <- function(pd) as.integer(.check(.Call(rmk_pd_int, .pd(pd), 3L)))
#' @export
is_plus_adequate <- function(pd) .flag(pd, 4L)
#' @export
is_minus_adequate <- function(pd) .flag(pd, 5L)
#' @export
component_count <- function(pd) .size(pd, 0L)
#' @export
seifert_circle_count <- function(pd) .size(pd, 1L)
#' @export
all_a_state_circles <- function(pd) .size(pd, 2L)
#' @export
all_b_state_circles <- function(pd) .size(pd, 3L)
#' @export
braid_index_lower_bound <- function(pd) .size(pd, 4L)
#' @export
kink_count <- function(pd) .size(pd, 5L)
#' @export
linking_number <- function(pd, i, j) {
  as.integer(.check(.Call(rmk_linking, .pd(pd), i, j)))
}
#' @export
mirror <- function(pd) .check(.Call(rmk_mirror, .pd(pd)))
#' @export
remove_kinks <- function(pd) .check(.Call(rmk_remove_kinks, .pd(pd)))

# Fox colourings: counts are decimal strings, because they can exceed 2^53.
#' @export
fox_coloring_count <- function(pd, p) .check(.Call(rmk_fox, .pd(pd), p, 0L))
#' @export
fox_coloring_count_mod <- function(pd, n) .check(.Call(rmk_fox, .pd(pd), n, 1L))
#' @export
is_fox_colorable <- function(pd, n) as.logical(.check(.Call(rmk_fox, .pd(pd), n, 2L)))

#' @export
braid_closure <- function(b) .check(.Call(rmk_closure, .bw(b)))
#' @export
exponent_sum <- function(b) as.integer(.check(.Call(rmk_braid_int, .bw(b), 1L)))
#' @export
handle_reduce <- function(b) .check(.Call(rmk_braid_braid, .bw(b), 0L))
#' @export
is_trivial_braid <- function(b) as.logical(.check(.Call(rmk_braid_int, .bw(b), 0L)))
#' @export
braids_equal <- function(a, b) as.logical(.check(.Call(rmk_braid2_int, .bw(a), .bw(b), 0L)))
#' @export
sigma_compare <- function(a, b) as.integer(.check(.Call(rmk_braid2_int, .bw(a), .bw(b), 1L)))
#' @export
burau_matrix <- function(b) .check(.Call(rmk_burau, .bw(b)))

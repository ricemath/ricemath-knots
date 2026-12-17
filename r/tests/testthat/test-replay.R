# Replays every row of the repository fixture table (tests/fixtures/exact.tsv) through the R package.
# The table is found through RICEMATH_KNOTS_FIXTURES, or by walking up from the test folder.

find_table <- function() {
  env <- Sys.getenv("RICEMATH_KNOTS_FIXTURES", "")
  if (nzchar(env)) return(env)
  dir <- normalizePath(".")
  for (k in 1:6) {
    cand <- file.path(dir, "tests", "fixtures", "exact.tsv")
    if (file.exists(cand)) return(cand)
    dir <- dirname(dir)
  }
  NA_character_
}

table_path <- find_table()

read_rows <- function(path) {
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  parts <- strsplit(lines[-1], "\t", fixed = TRUE)
  lapply(parts, function(p) {
    p <- c(p, rep("-", 8 - length(p)))
    list(fn = p[1], case = p[2], pd = p[3], braid = p[4], ints = p[5], error = p[6], o = p[7])
  })
}

nums <- function(s) if (identical(s, "-") || !nzchar(s)) numeric(0) else as.numeric(strsplit(s, ";", fixed = TRUE)[[1]])

parse_pd <- function(s) {
  if (identical(s, "-")) return(pd_code())
  do.call(pd_code, lapply(strsplit(s, ";", fixed = TRUE)[[1]], function(r) as.integer(strsplit(r, ",")[[1]])))
}

parse_braid <- function(s) {
  one <- function(t) {
    sp <- strsplit(t, ":", fixed = TRUE)[[1]]
    letters <- if (length(sp) < 2L || !nzchar(sp[2])) integer(0) else as.integer(strsplit(sp[2], ",")[[1]])
    braid_word(as.integer(sp[1]), letters)
  }
  lapply(strsplit(s, "|", fixed = TRUE)[[1]], one)
}

poly2_flat <- function(p) {
  m <- p$coeffs
  nz <- which(m != 0, arr.ind = TRUE)
  if (nrow(nz) == 0L) return(c(0, 0, 0, 0))
  vr <- range(nz[, 1]); zr <- range(nz[, 2])
  sub <- m[vr[1]:vr[2], zr[1]:zr[2], drop = FALSE]
  c(p$v_min + vr[1] - 1, p$z_min + zr[1] - 1, nrow(sub), ncol(sub), as.vector(t(sub)))
}

pd_flat <- function(p) {
  n <- nrow(p$crossings)
  if (n == 0L) return(0)
  c(n, as.vector(t(cbind(p$crossings, p$signs))))
}

call_row <- function(r) {
  pd <- if (identical(r$braid, "-")) parse_pd(r$pd) else NULL
  b <- if (!identical(r$braid, "-")) parse_braid(r$braid) else NULL
  ints <- nums(r$ints)
  f <- get(r$fn, envir = asNamespace("ricemathknots"))
  switch(r$fn,
    linking_number = f(pd, ints[1], ints[2]),
    fox_coloring_count = f(pd, ints[1]),
    braids_equal = , sigma_compare = f(b[[1]], b[[2]]),
    braid_closure = , exponent_sum = , handle_reduce = , is_trivial_braid = f(b[[1]]),
    f(pd))
}

flatten <- function(fn, v) {
  switch(fn,
    alexander_polynomial = , conway_polynomial = , kauffman_bracket = , jones_polynomial = c(v$low, v$coeffs),
    homfly_polynomial = poly2_flat(v),
    mirror = , braid_closure = pd_flat(v),
    handle_reduce = c(v$strands, v$letters),
    fox_coloring_count = v,
    as.numeric(v))
}

test_that("fixture table is found", {
  expect_false(is.na(table_path))
})

test_that("every fixture row agrees with the C library", {
  skip_if(is.na(table_path))
  rows <- read_rows(table_path)
  expect_gt(length(rows), 1000)
  bad <- character(0)
  for (r in rows) {
    label <- paste(r$fn, r$case, r$ints)
    if (!identical(r$error, "-")) {
      got <- tryCatch(call_row(r), ricemath_knots_error = function(e) e)
      want <- if (r$error == "NoValue") "no_value" else "invalid_input"
      if (!inherits(got, "ricemath_knots_error") || !identical(got$kind, want)) bad <- c(bad, label)
    } else {
      got <- tryCatch(flatten(r$fn, call_row(r)), error = function(e) conditionMessage(e))
      want <- if (r$fn == "fox_coloring_count") r$o else nums(r$o)
      ok <- if (r$fn == "fox_coloring_count") identical(got, want) else isTRUE(all.equal(got, want, check.attributes = FALSE))
      if (!ok) bad <- c(bad, label)
    }
  }
  expect_identical(bad, character(0))
})

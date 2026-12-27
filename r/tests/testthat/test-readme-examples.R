# Runs the examples of r/README.md in page order, in one new environment.
# Run: the Quick start block, the Setup block and every block that follows an "**Example:**" label.
# Left out: the install commands and the "**Call:**" blocks, which only show how a function is called.
# The test fails when the page is missing, when it has no examples, or when one example stops.

find_readme <- function() {
  dir <- normalizePath(".", mustWork = FALSE)
  for (k in 1:6) {
    cand <- file.path(dir, "README.md")
    if (file.exists(cand) && any(grepl("^# ricemathknots \\(R\\)", readLines(cand, n = 1, warn = FALSE)))) {
      return(cand)
    }
    parent <- dirname(dir)
    if (parent == dir) break
    dir <- parent
  }
  NA_character_
}

readme_examples <- function(path) {
  lines <- readLines(path, warn = FALSE)
  out <- character()
  in_block <- FALSE
  keep <- FALSE
  section <- ""
  prev <- ""
  buf <- character()
  for (ln in lines) {
    if (!in_block) {
      if (startsWith(ln, "## ")) section <- ln
      if (startsWith(ln, "```r")) {
        in_block <- TRUE
        buf <- character()
        keep <- grepl("^\\*\\*(Example|Setup):\\*\\*", prev) || section == "## Quick start"
      } else if (nzchar(trimws(ln))) {
        prev <- trimws(ln)
      }
    } else if (startsWith(ln, "```")) {
      in_block <- FALSE
      if (keep) out <- c(out, paste(buf, collapse = "\n"))
      prev <- ""
    } else {
      buf <- c(buf, ln)
    }
  }
  out
}

test_that("the examples of the R page run in order in one new environment", {
  path <- find_readme()
  if (is.na(path)) fail("r/README.md is not found")
  blocks <- readme_examples(path)
  expect_gt(length(blocks), 5L)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    res <- tryCatch(
      {
        invisible(capture.output(eval(parse(text = blocks[[i]]), envir = env)))
        NULL
      },
      error = function(e) conditionMessage(e)
    )
    if (!is.null(res)) {
      fail(paste0("example ", i, " stopped: ", res, "\n", blocks[[i]]))
    }
  }
})

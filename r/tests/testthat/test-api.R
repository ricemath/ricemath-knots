trefoil <- pd_code(c(1, 5, 2, 4), c(3, 1, 4, 6), c(5, 3, 6, 2))

test_that("the version is a string", {
  expect_match(knots_version(), "^[0-9]+\\.[0-9]+")
})

test_that("functions the fixtures do not cover give the C result", {
  expect_true(is.logical(is_plus_adequate(trefoil)))
  expect_true(is.logical(is_minus_adequate(trefoil)))
  expect_true(arf_invariant(trefoil) %in% c(0L, 1L))
  expect_gte(braid_index_lower_bound(trefoil), 2)
  expect_gte(all_a_state_circles(trefoil), 1)
  expect_gte(all_b_state_circles(trefoil), 1)
  expect_identical(kink_count(trefoil), 0)
  k <- remove_kinks(trefoil)
  expect_equal(nrow(k$pd$crossings), 3L)
  expect_true(is_fox_colorable(trefoil, 3))
  expect_identical(fox_coloring_count_mod(trefoil, 3), fox_coloring_count(trefoil, 3))
})

test_that("burau matrix has strands squared entries", {
  m <- burau_matrix(braid_word(3, c(1, -2)))
  expect_length(m, 9L)
  expect_named(m[[1]], c("low", "coeffs"))
})

test_that("rejected input gives an R error and the session goes on", {
  e <- tryCatch(linking_number(trefoil, 5, 0), ricemath_knots_error = function(e) e)
  expect_s3_class(e, "ricemath_knots_error")
  expect_identical(e$kind, "invalid_input")
  expect_true(e$status != 0L)
  expect_error(braid_word(1, 1) |> is_trivial_braid(), class = "ricemath_knots_error")
  expect_error(alexander_polynomial(pd_code(c(1, 2, 3, 9))), class = "ricemath_knots_error")
  expect_equal(component_count(trefoil), 1)
})

test_that("bad argument shapes are R errors", {
  expect_error(writhe("x"), "matrix")
  expect_error(writhe(matrix(300L, 1, 4)), "0 to 255")
  expect_error(writhe(matrix(1L, 65, 4)), "more than")
  expect_error(is_trivial_braid(braid_word(3, rep(1, 65))), "at most")
  expect_error(is_trivial_braid(1), "braid_word")
  expect_error(fox_coloring_count(trefoil, 2.5), "whole number")
  expect_error(pd_code(1:3), "4 labels")
})

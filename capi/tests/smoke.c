/* C99 ABI and value checks for every exported function. */
#include "ricemath_knots.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static rm_knots_poly2 two;
static uint64_t workspace[33280];
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
static void layouts(void)
{
    CHECK(sizeof(rm_knots_pd) == 324);
    CHECK(offsetof(rm_knots_pd, crossings) == 4);
    CHECK(offsetof(rm_knots_pd, signs) == 260);
    CHECK(sizeof(rm_knots_braid) == 72);
    CHECK(offsetof(rm_knots_braid, len) == 4);
    CHECK(offsetof(rm_knots_braid, letters) == 8);
    CHECK(sizeof(rm_knots_laurent) == 1032);
    CHECK(offsetof(rm_knots_laurent, len) == 4);
    CHECK(offsetof(rm_knots_laurent, coeffs) == 8);
    CHECK(sizeof(rm_knots_poly2) == 16384);
}
static void details(const rm_knots_pd *t)
{
    rm_knots_error_detail d;
    int32_t v = 0;
    CHECK(sizeof(rm_knots_error_detail) == 208);
    CHECK(offsetof(rm_knots_error_detail, code) == 0);
    CHECK(offsetof(rm_knots_error_detail, set) == 4);
    CHECK(offsetof(rm_knots_error_detail, expected) == 8);
    CHECK(offsetof(rm_knots_error_detail, found) == 16);
    CHECK(offsetof(rm_knots_error_detail, index) == 24);
    CHECK(offsetof(rm_knots_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_knots_error_detail, found_value) == 40);
    CHECK(offsetof(rm_knots_error_detail, field) == 48);
    CHECK(offsetof(rm_knots_error_detail, reason) == 80);
    CHECK(rm_knots_linking_number(t, 0, 1, &v, &d) == 769);
    CHECK(d.code == 769 && d.set == 0);
    CHECK(strcmp(d.field, "j") == 0);
    CHECK(strcmp(d.reason, "must be below the component count and differ from i") == 0);
    CHECK(rm_knots_writhe(t, NULL, &d) == 515);
    CHECK(d.code == 515 && strcmp(d.field, "out") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_knots_writhe(t, &v, &d) == 0);
    CHECK(d.code == 0 && d.set == 0 && d.expected == 0 && d.found == 0 && d.index == 0);
    CHECK(d.expected_value == 0 && d.found_value == 0);
    for (size_t k = 0; k < sizeof(d.field); ++k) { CHECK(d.field[k] == 0); }
    for (size_t k = 0; k < sizeof(d.reason); ++k) { CHECK(d.reason[k] == 0); }
}
static void values(const rm_knots_pd *t)
{
    int32_t v = 0;
    size_t n = 0;
    uint64_t lo = 0;
    uint64_t hi = 0;
    rm_knots_laurent p = {0};
    rm_knots_laurent matrix[4];
    rm_knots_braid b = {2, 3, {1, 1, 1}};
    CHECK(rm_knots_arf_invariant(t, &v, NULL) == 0);
    CHECK(rm_knots_fox_coloring_count_mod(t, 6, &lo, &hi, NULL) == 0);
    CHECK(rm_knots_is_fox_colorable(t, 6, &v, NULL) == 0);
    CHECK(rm_knots_burau_matrix(&b, workspace, 4, matrix, &n, NULL) == 0 && n == 4);
    CHECK(rm_knots_writhe(t, &v, NULL) == 0 && v == 3);
    CHECK(rm_knots_component_count(t, &n, NULL) == 0 && n == 1);
    CHECK(rm_knots_seifert_circle_count(t, &n, NULL) == 0 && n == 2);
    CHECK(rm_knots_is_alternating(t, &v, NULL) == 0 && v == 1);
    CHECK(rm_knots_is_tricolorable(t, &v, NULL) == 0 && v == 1);
    CHECK(rm_knots_knot_determinant(t, &lo, NULL) == 0 && lo == 3);
    CHECK(rm_knots_fox_coloring_count(t, 3, &lo, &hi, NULL) == 0 && lo == 9 && hi == 0);
    CHECK(rm_knots_alexander_polynomial(t, &p, NULL) == 0 && p.low == -1 && p.len == 3 && p.coeffs[0] == 1 && p.coeffs[1] == -1 && p.coeffs[2] == 1);
    CHECK(rm_knots_conway_polynomial(t, &p, NULL) == 0 && p.low == 0 && p.len == 3 && p.coeffs[0] == 1 && p.coeffs[1] == 0 && p.coeffs[2] == 1);
}
static void values_braids(const rm_knots_pd *t)
{
    int32_t v = 0;
    rm_knots_pd image = {0};
    rm_knots_braid b = {2, 3, {1, 1, 1}};
    rm_knots_braid cancel = {3, 2, {1, -1}};
    rm_knots_braid reduced = {0};
    CHECK(rm_knots_mirror(t, &image, NULL) == 0 && image.signs[0] == -1 && image.signs[1] == -1 && image.signs[2] == -1);
    CHECK(rm_knots_braid_closure(&b, &image, NULL) == 0 && image.count == t->count && memcmp(image.crossings, t->crossings, sizeof(t->crossings)) == 0);
    CHECK(rm_knots_exponent_sum(&b, &v, NULL) == 0 && v == 3);
    CHECK(rm_knots_handle_reduce(&cancel, &reduced, NULL) == 0 && reduced.len == 0);
    CHECK(rm_knots_is_trivial_braid(&cancel, &v, NULL) == 0 && v == 1);
    CHECK(rm_knots_braids_equal(&cancel, &reduced, &v, NULL) == 0 && v == 1);
    CHECK(rm_knots_sigma_compare(&b, &b, &v, NULL) == 0 && v == 0);
}
static void values_more(const rm_knots_pd *t)
{
    int32_t v = 0;
    size_t n = 0;
    rm_knots_laurent p = {0};
    rm_knots_pd image = {0};
    const rm_knots_pd hopf = {2, {{3, 2, 4, 1}, {2, 3, 1, 4}}, {0}};
    CHECK(rm_knots_linking_number(&hopf, 0, 1, &v, NULL) == 0);
    CHECK(rm_knots_kauffman_bracket(t, &p, NULL) == 0);
    CHECK(rm_knots_jones_polynomial(t, &p, NULL) == 0);
    CHECK(rm_knots_homfly_polynomial(t, &two, NULL) == 0);
    CHECK(rm_knots_all_a_state_circles(t, &n, NULL) == 0 && n > 0);
    CHECK(rm_knots_all_b_state_circles(t, &n, NULL) == 0 && n > 0);
    CHECK(rm_knots_is_plus_adequate(t, &v, NULL) == 0 && v == 1);
    CHECK(rm_knots_is_minus_adequate(t, &v, NULL) == 0 && v == 1);
    CHECK(rm_knots_braid_index_lower_bound(t, &n, NULL) == 0 && n > 0);
    CHECK(rm_knots_kink_count(t, &n, NULL) == 0 && n == 0);
    CHECK(rm_knots_remove_kinks(t, &image, &n, NULL) == 0 && image.count == t->count && n == 0);
}
static void errors(rm_knots_pd t)
{
    int32_t v = 12345;
    uint64_t lo = 123;
    uint64_t hi = 456;
    const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    CHECK(rm_knots_linking_number(&t, 0, 1, &v, NULL) == 769 && v == 12345);
    CHECK(rm_knots_fox_coloring_count(&t, 0, &lo, &hi, NULL) == 513 && lo == 123 && hi == 456);
    CHECK(rm_knots_writhe(&t, NULL, NULL) == 515);
    t.count = 65;
    CHECK(rm_knots_writhe(&t, &v, NULL) == 257 && v == 12345);
    CHECK(rm_knots_error_kind(257) == 1);
    CHECK(strcmp(rm_knots_error_kind_name(257), "invalid_input") == 0);
    for (size_t k = 0; k < sizeof(names) / sizeof(names[0]); ++k) {
        CHECK(strcmp(rm_knots_error_kind_name((int32_t)k), names[k]) == 0);
    }
    CHECK(strcmp(rm_knots_error_kind_name(99), "unknown") == 0);
    CHECK(rm_knots_version()[0] != '\0');
}
int main(void)
{
    const rm_knots_pd t = {3, {{4, 2, 5, 1}, {2, 6, 3, 5}, {6, 4, 1, 3}}, {0}};
    layouts();
    details(&t);
    if (!failed) { values(&t); values_braids(&t); values_more(&t); errors(t); }
    (void)printf("%u checks\n", checks);
    return failed;
}

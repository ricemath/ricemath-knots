/* C99 examples of docs/c-api.md: one function for each library function. Each prints its result. */
#include "ricemath_knots.h"
#include <stdio.h>
#include <stdlib.h>

struct inputs {
    rm_knots_braid b3;
    rm_knots_braid b1;
    rm_knots_braid b2;
    rm_knots_braid empty3;
    rm_knots_braid longword;
    rm_knots_pd trefoil;
    rm_knots_pd hopf;
    rm_knots_pd kink;
};

/* Stop the program when a call does not return status 0. */
static void check(int32_t code)
{
    if (code != RM_KNOTS_OK) {
        (void)puts("call failed");
        exit(EXIT_FAILURE);
    }
}
static void show_laurent(const rm_knots_laurent *p)
{
    (void)printf("low=%d coeffs=", p->low);
    for (uint32_t k = 0; k < p->len; ++k) {
        (void)printf("%s%lld", k == 0 ? "" : ",", (long long)p->coeffs[k]);
    }
    (void)putchar('\n');
}
static void show_pd(const rm_knots_pd *d)
{
    if (d->count == 0) {
        (void)puts("(no crossings)");
        return;
    }
    for (uint32_t k = 0; k < d->count; ++k) {
        (void)printf("%s[%u,%u,%u,%u;%d]", k == 0 ? "" : " ", (unsigned)d->crossings[k][0],
            (unsigned)d->crossings[k][1], (unsigned)d->crossings[k][2], (unsigned)d->crossings[k][3],
            (int)d->signs[k]);
    }
    (void)putchar('\n');
}
static void show_braid(const rm_knots_braid *b)
{
    (void)printf("strands=%u letters=", (unsigned)b->strands);
    for (uint32_t k = 0; k < b->len; ++k) {
        (void)printf("%s%d", k == 0 ? "" : ",", (int)b->letters[k]);
    }
    (void)putchar('\n');
}
static void show_poly2(const rm_knots_poly2 *p)
{
    for (int a = 0; a < 64; ++a) {
        for (int b = 0; b < 32; ++b) {
            if (p->coeffs[a][b] != 0) {
                (void)printf("v^%d z^%d: %lld\n", a - 32, b - 12, (long long)p->coeffs[a][b]);
            }
        }
    }
}
static void ex_component_count(const struct inputs *in)
{
    size_t out = 0;
    check(rm_knots_component_count(&in->hopf, &out, NULL));
    (void)printf("%zu\n", out);
}
static void ex_writhe(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_writhe(&in->trefoil, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_linking_number(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_linking_number(&in->hopf, 0, 1, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_seifert_circle_count(const struct inputs *in)
{
    size_t out = 0;
    check(rm_knots_seifert_circle_count(&in->trefoil, &out, NULL));
    (void)printf("%zu\n", out);
}
static void ex_braid_closure(const struct inputs *in)
{
    rm_knots_pd out = {0};
    check(rm_knots_braid_closure(&in->b3, &out, NULL));
    show_pd(&out);
}
static void ex_exponent_sum(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_exponent_sum(&in->b3, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_handle_reduce(const struct inputs *in)
{
    rm_knots_braid out = {0};
    check(rm_knots_handle_reduce(&in->longword, &out, NULL));
    show_braid(&out);
}
static void ex_is_trivial_braid(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_is_trivial_braid(&in->longword, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_braids_equal(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_braids_equal(&in->longword, &in->empty3, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_sigma_compare(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_sigma_compare(&in->b3, &in->b1, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_burau_matrix(const struct inputs *in)
{
    static uint64_t workspace[33280];
    rm_knots_laurent entries[4];
    size_t written = 0;
    check(rm_knots_burau_matrix(&in->b3, workspace, 4, entries, &written, NULL));
    for (size_t k = 0; k < written; ++k) { show_laurent(&entries[k]); }
}
static void ex_alexander_polynomial(const struct inputs *in)
{
    rm_knots_laurent out = {0};
    check(rm_knots_alexander_polynomial(&in->trefoil, &out, NULL));
    show_laurent(&out);
}
static void ex_conway_polynomial(const struct inputs *in)
{
    rm_knots_laurent out = {0};
    check(rm_knots_conway_polynomial(&in->trefoil, &out, NULL));
    show_laurent(&out);
}
static void ex_knot_determinant(const struct inputs *in)
{
    uint64_t out = 0;
    check(rm_knots_knot_determinant(&in->trefoil, &out, NULL));
    (void)printf("%llu\n", (unsigned long long)out);
}
static void ex_arf_invariant(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_arf_invariant(&in->trefoil, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_kauffman_bracket(const struct inputs *in)
{
    rm_knots_laurent out = {0};
    check(rm_knots_kauffman_bracket(&in->trefoil, &out, NULL));
    show_laurent(&out);
}
static void ex_jones_polynomial(const struct inputs *in)
{
    rm_knots_laurent out = {0};
    check(rm_knots_jones_polynomial(&in->trefoil, &out, NULL));
    show_laurent(&out);
}
static void ex_homfly_polynomial(const struct inputs *in)
{
    static rm_knots_poly2 out;
    check(rm_knots_homfly_polynomial(&in->trefoil, &out, NULL));
    show_poly2(&out);
}
static void ex_braid_index_lower_bound(const struct inputs *in)
{
    size_t out = 0;
    check(rm_knots_braid_index_lower_bound(&in->trefoil, &out, NULL));
    (void)printf("%zu\n", out);
}
static void ex_is_alternating(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_is_alternating(&in->trefoil, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_kink_count(const struct inputs *in)
{
    size_t out = 0;
    check(rm_knots_kink_count(&in->kink, &out, NULL));
    (void)printf("%zu\n", out);
}
static void ex_remove_kinks(const struct inputs *in)
{
    rm_knots_pd out = {0};
    size_t dropped = 0;
    check(rm_knots_remove_kinks(&in->kink, &out, &dropped, NULL));
    show_pd(&out);
    (void)printf("dropped=%zu\n", dropped);
}
static void ex_mirror(const struct inputs *in)
{
    rm_knots_pd out = {0};
    check(rm_knots_mirror(&in->trefoil, &out, NULL));
    show_pd(&out);
}
static void ex_is_plus_adequate(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_is_plus_adequate(&in->trefoil, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_is_minus_adequate(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_is_minus_adequate(&in->trefoil, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_all_a_state_circles(const struct inputs *in)
{
    size_t out = 0;
    check(rm_knots_all_a_state_circles(&in->trefoil, &out, NULL));
    (void)printf("%zu\n", out);
}
static void ex_all_b_state_circles(const struct inputs *in)
{
    size_t out = 0;
    check(rm_knots_all_b_state_circles(&in->trefoil, &out, NULL));
    (void)printf("%zu\n", out);
}
static void ex_fox_coloring_count(const struct inputs *in)
{
    uint64_t lo = 0;
    uint64_t hi = 0;
    check(rm_knots_fox_coloring_count(&in->trefoil, 3, &lo, &hi, NULL));
    (void)printf("lo=%llu hi=%llu\n", (unsigned long long)lo, (unsigned long long)hi);
}
static void ex_fox_coloring_count_mod(const struct inputs *in)
{
    uint64_t lo = 0;
    uint64_t hi = 0;
    check(rm_knots_fox_coloring_count_mod(&in->trefoil, 4, &lo, &hi, NULL));
    (void)printf("lo=%llu hi=%llu\n", (unsigned long long)lo, (unsigned long long)hi);
}
static void ex_is_fox_colorable(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_is_fox_colorable(&in->trefoil, 5, &out, NULL));
    (void)printf("%d\n", (int)out);
}
static void ex_is_tricolorable(const struct inputs *in)
{
    int32_t out = 0;
    check(rm_knots_is_tricolorable(&in->trefoil, &out, NULL));
    (void)printf("%d\n", (int)out);
}

struct example {
    const char *name;
    void (*run)(const struct inputs *in);
};

int main(void)
{
    struct inputs in = {{2, 3, {1, 1, 1}}, {2, 1, {1}}, {2, 2, {1, 1}}, {3, 0, {0}}, {3, 6, {1, 2, 1, -2, -1, -2}},
        {0, {{0}}, {0}}, {0, {{0}}, {0}}, {0, {{0}}, {0}}};
    const struct example examples[] = {
        {"component_count", ex_component_count},
        {"writhe", ex_writhe},
        {"linking_number", ex_linking_number},
        {"seifert_circle_count", ex_seifert_circle_count},
        {"braid_closure", ex_braid_closure},
        {"exponent_sum", ex_exponent_sum},
        {"handle_reduce", ex_handle_reduce},
        {"is_trivial_braid", ex_is_trivial_braid},
        {"braids_equal", ex_braids_equal},
        {"sigma_compare", ex_sigma_compare},
        {"burau_matrix", ex_burau_matrix},
        {"alexander_polynomial", ex_alexander_polynomial},
        {"conway_polynomial", ex_conway_polynomial},
        {"knot_determinant", ex_knot_determinant},
        {"arf_invariant", ex_arf_invariant},
        {"kauffman_bracket", ex_kauffman_bracket},
        {"jones_polynomial", ex_jones_polynomial},
        {"homfly_polynomial", ex_homfly_polynomial},
        {"braid_index_lower_bound", ex_braid_index_lower_bound},
        {"is_alternating", ex_is_alternating},
        {"kink_count", ex_kink_count},
        {"remove_kinks", ex_remove_kinks},
        {"mirror", ex_mirror},
        {"is_plus_adequate", ex_is_plus_adequate},
        {"is_minus_adequate", ex_is_minus_adequate},
        {"all_a_state_circles", ex_all_a_state_circles},
        {"all_b_state_circles", ex_all_b_state_circles},
        {"fox_coloring_count", ex_fox_coloring_count},
        {"fox_coloring_count_mod", ex_fox_coloring_count_mod},
        {"is_fox_colorable", ex_is_fox_colorable},
        {"is_tricolorable", ex_is_tricolorable},
    };
    check(rm_knots_braid_closure(&in.b3, &in.trefoil, NULL));
    check(rm_knots_braid_closure(&in.b2, &in.hopf, NULL));
    check(rm_knots_braid_closure(&in.b1, &in.kink, NULL));
    for (size_t k = 0; k < sizeof examples / sizeof examples[0]; ++k) {
#ifdef MARK
        (void)printf("@@%s\n", examples[k].name);
#endif
        examples[k].run(&in);
    }
    return 0;
}

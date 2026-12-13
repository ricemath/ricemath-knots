/* C99 examples of docs/c-api.md: one block for each function. Each block prints its result. */
#include "ricemath_knots.h"
#include <stdio.h>
#include <stdlib.h>

/* Stop the program when a call does not return status 0. */
#define CHECK(call) do { if ((call) != RM_KNOTS_OK) { (void)puts("call failed"); exit(EXIT_FAILURE); } } while (0)
#ifdef MARK
#define BEGIN(name) (void)puts("@@" #name)
#else
#define BEGIN(name) ((void)0)
#endif

static void show_laurent(const rm_knots_laurent *p)
{
    printf("low=%d coeffs=", (int)p->low);
    for (uint32_t k = 0; k < p->len; ++k) { printf("%s%lld", k == 0 ? "" : ",", (long long)p->coeffs[k]); }
    (void)putchar('\n');
}
static void show_pd(const rm_knots_pd *d)
{
    if (d->count == 0) { (void)puts("(no crossings)"); return; }
    for (uint32_t k = 0; k < d->count; ++k) {
        printf("%s[%u,%u,%u,%u;%d]", k == 0 ? "" : " ", (unsigned)d->crossings[k][0], (unsigned)d->crossings[k][1],
            (unsigned)d->crossings[k][2], (unsigned)d->crossings[k][3], (int)d->signs[k]);
    }
    (void)putchar('\n');
}
static void show_braid(const rm_knots_braid *b)
{
    printf("strands=%u letters=", (unsigned)b->strands);
    for (uint32_t k = 0; k < b->len; ++k) { printf("%s%d", k == 0 ? "" : ",", (int)b->letters[k]); }
    (void)putchar('\n');
}
static void show_poly2(const rm_knots_poly2 *p)
{
    for (int a = 0; a < 64; ++a) {
        for (int b = 0; b < 32; ++b) {
            if (p->coeffs[a][b] != 0) { printf("v^%d z^%d: %lld\n", a - 32, b - 12, (long long)p->coeffs[a][b]); }
        }
    }
}

int main(void)
{
    const rm_knots_braid b3 = {2, 3, {1, 1, 1}};
    const rm_knots_braid b1 = {2, 1, {1}};
    const rm_knots_braid b2 = {2, 2, {1, 1}};
    const rm_knots_braid empty3 = {3, 0, {0}};
    const rm_knots_braid longword = {3, 6, {1, 2, 1, -2, -1, -2}};
    rm_knots_pd trefoil = {0};
    rm_knots_pd hopf = {0};
    rm_knots_pd kink = {0};
    CHECK(rm_knots_braid_closure(&b3, &trefoil, NULL));
    CHECK(rm_knots_braid_closure(&b2, &hopf, NULL));
    CHECK(rm_knots_braid_closure(&b1, &kink, NULL));
    {
        BEGIN(component_count);
        size_t out = 0;
        CHECK(rm_knots_component_count(&hopf, &out, NULL));
        printf("%zu\n", out);
    }
    {
        BEGIN(writhe);
        int32_t out = 0;
        CHECK(rm_knots_writhe(&trefoil, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(linking_number);
        int32_t out = 0;
        CHECK(rm_knots_linking_number(&hopf, 0, 1, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(seifert_circle_count);
        size_t out = 0;
        CHECK(rm_knots_seifert_circle_count(&trefoil, &out, NULL));
        printf("%zu\n", out);
    }
    {
        BEGIN(braid_closure);
        rm_knots_pd out = {0};
        CHECK(rm_knots_braid_closure(&b3, &out, NULL));
        show_pd(&out);
    }
    {
        BEGIN(exponent_sum);
        int32_t out = 0;
        CHECK(rm_knots_exponent_sum(&b3, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(handle_reduce);
        rm_knots_braid out = {0};
        CHECK(rm_knots_handle_reduce(&longword, &out, NULL));
        show_braid(&out);
    }
    {
        BEGIN(is_trivial_braid);
        int32_t out = 0;
        CHECK(rm_knots_is_trivial_braid(&longword, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(braids_equal);
        int32_t out = 0;
        CHECK(rm_knots_braids_equal(&longword, &empty3, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(sigma_compare);
        int32_t out = 0;
        CHECK(rm_knots_sigma_compare(&b3, &b1, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(burau_matrix);
        static uint64_t workspace[33280];
        rm_knots_laurent entries[4];
        size_t written = 0;
        CHECK(rm_knots_burau_matrix(&b3, workspace, 4, entries, &written, NULL));
        for (size_t k = 0; k < written; ++k) { show_laurent(&entries[k]); }
    }
    {
        BEGIN(alexander_polynomial);
        rm_knots_laurent out = {0};
        CHECK(rm_knots_alexander_polynomial(&trefoil, &out, NULL));
        show_laurent(&out);
    }
    {
        BEGIN(conway_polynomial);
        rm_knots_laurent out = {0};
        CHECK(rm_knots_conway_polynomial(&trefoil, &out, NULL));
        show_laurent(&out);
    }
    {
        BEGIN(knot_determinant);
        uint64_t out = 0;
        CHECK(rm_knots_knot_determinant(&trefoil, &out, NULL));
        printf("%llu\n", (unsigned long long)out);
    }
    {
        BEGIN(arf_invariant);
        int32_t out = 0;
        CHECK(rm_knots_arf_invariant(&trefoil, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(kauffman_bracket);
        rm_knots_laurent out = {0};
        CHECK(rm_knots_kauffman_bracket(&trefoil, &out, NULL));
        show_laurent(&out);
    }
    {
        BEGIN(jones_polynomial);
        rm_knots_laurent out = {0};
        CHECK(rm_knots_jones_polynomial(&trefoil, &out, NULL));
        show_laurent(&out);
    }
    {
        BEGIN(homfly_polynomial);
        static rm_knots_poly2 out;
        CHECK(rm_knots_homfly_polynomial(&trefoil, &out, NULL));
        show_poly2(&out);
    }
    {
        BEGIN(braid_index_lower_bound);
        size_t out = 0;
        CHECK(rm_knots_braid_index_lower_bound(&trefoil, &out, NULL));
        printf("%zu\n", out);
    }
    {
        BEGIN(is_alternating);
        int32_t out = 0;
        CHECK(rm_knots_is_alternating(&trefoil, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(kink_count);
        size_t out = 0;
        CHECK(rm_knots_kink_count(&kink, &out, NULL));
        printf("%zu\n", out);
    }
    {
        BEGIN(remove_kinks);
        rm_knots_pd out = {0};
        size_t dropped = 0;
        CHECK(rm_knots_remove_kinks(&kink, &out, &dropped, NULL));
        show_pd(&out);
        printf("dropped=%zu\n", dropped);
    }
    {
        BEGIN(mirror);
        rm_knots_pd out = {0};
        CHECK(rm_knots_mirror(&trefoil, &out, NULL));
        show_pd(&out);
    }
    {
        BEGIN(is_plus_adequate);
        int32_t out = 0;
        CHECK(rm_knots_is_plus_adequate(&trefoil, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(is_minus_adequate);
        int32_t out = 0;
        CHECK(rm_knots_is_minus_adequate(&trefoil, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(all_a_state_circles);
        size_t out = 0;
        CHECK(rm_knots_all_a_state_circles(&trefoil, &out, NULL));
        printf("%zu\n", out);
    }
    {
        BEGIN(all_b_state_circles);
        size_t out = 0;
        CHECK(rm_knots_all_b_state_circles(&trefoil, &out, NULL));
        printf("%zu\n", out);
    }
    {
        BEGIN(fox_coloring_count);
        uint64_t lo = 0;
        uint64_t hi = 0;
        CHECK(rm_knots_fox_coloring_count(&trefoil, 3, &lo, &hi, NULL));
        printf("lo=%llu hi=%llu\n", (unsigned long long)lo, (unsigned long long)hi);
    }
    {
        BEGIN(fox_coloring_count_mod);
        uint64_t lo = 0;
        uint64_t hi = 0;
        CHECK(rm_knots_fox_coloring_count_mod(&trefoil, 4, &lo, &hi, NULL));
        printf("lo=%llu hi=%llu\n", (unsigned long long)lo, (unsigned long long)hi);
    }
    {
        BEGIN(is_fox_colorable);
        int32_t out = 0;
        CHECK(rm_knots_is_fox_colorable(&trefoil, 5, &out, NULL));
        printf("%d\n", (int)out);
    }
    {
        BEGIN(is_tricolorable);
        int32_t out = 0;
        CHECK(rm_knots_is_tricolorable(&trefoil, &out, NULL));
        printf("%d\n", (int)out);
    }
    return 0;
}

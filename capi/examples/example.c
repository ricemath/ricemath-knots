/* C99 example: close a braid and compute exact invariants. */
#include "ricemath_knots.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void require_success(int32_t code)
{
    if (code != RM_KNOTS_OK) { exit(EXIT_FAILURE); }
}
static void polynomial(const char *name, const rm_knots_laurent *p)
{
    (void)printf("%s: low=%" PRId32 " coeffs=", name, p->low);
    for (uint32_t k = 0; k < p->len; ++k) {
        (void)printf("%s%" PRId64, k == 0 ? "" : ",", p->coeffs[k]);
    }
    (void)putchar('\n');
}
int main(void)
{
    const rm_knots_braid b = {2, 3, {1, 1, 1}};
    const rm_knots_braid identity = {3, 6, {1, 2, 1, -2, -1, -2}};
    rm_knots_pd t = {0};
    rm_knots_laurent p = {0};
    rm_knots_error_detail detail = {0};
    int32_t v = 0;
    uint64_t determinant = 0;
    uint64_t lo = 0;
    uint64_t hi = 0;
    require_success(rm_knots_braid_closure(&b, &t, NULL));
    (void)printf("closure:");
    for (uint32_t k = 0; k < t.count; ++k) {
        (void)printf(" [%u,%u,%u,%u;%d]", (unsigned)t.crossings[k][0],
            (unsigned)t.crossings[k][1], (unsigned)t.crossings[k][2],
            (unsigned)t.crossings[k][3], (int)t.signs[k]);
    }
    (void)putchar('\n');
    require_success(rm_knots_writhe(&t, &v, NULL));
    (void)printf("writhe: %" PRId32 "\n", v);
    require_success(rm_knots_jones_polynomial(&t, &p, NULL));
    polynomial("Jones (s=t^(1/2))", &p);
    require_success(rm_knots_alexander_polynomial(&t, &p, NULL));
    polynomial("Alexander (t)", &p);
    require_success(rm_knots_knot_determinant(&t, &determinant, NULL));
    (void)printf("determinant: %" PRIu64 "\n", determinant);
    require_success(rm_knots_fox_coloring_count(&t, 3, &lo, &hi, NULL));
    (void)printf("Fox p=3: lo=%" PRIu64 " hi=%" PRIu64 "\n", lo, hi);
    require_success(rm_knots_is_trivial_braid(&identity, &v, NULL));
    (void)printf("trivial braid: %" PRId32 "\n", v);
    const int32_t code = rm_knots_linking_number(&t, 0, 1, &v, &detail);
    (void)printf("linking: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32 " field=%s\n",
        code, rm_knots_error_kind(code), rm_knots_error_kind_name(code), code / 256 - 1, detail.field);
    return EXIT_SUCCESS;
}

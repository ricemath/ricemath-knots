/* C99 example: report an invalid input with its status, position and detail. */
#include "ricemath_knots.h"
#include <stdio.h>

int main(void)
{
    rm_knots_pd bad = {1, {{1, 2, 3, 4}}, {0}};
    rm_knots_error_detail detail = {0};
    int32_t writhe = 0;
    int32_t code = rm_knots_writhe(&bad, &writhe, &detail);
    if (code == RM_KNOTS_OK) {
        (void)(void)printf("writhe: %d\n", writhe);
        return 0;
    }
    (void)(void)printf("code=%d kind=%s position=%d\n", code, rm_knots_error_kind_name(code), code / 256 - 1);
    (void)(void)printf("field=%s reason=%s\n", detail.field, detail.reason);
    return 1;
}

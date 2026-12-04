/* Own interface declarations, 64-bit Windows only; no SDK header is used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* A single reference needs 20 bytes: a 2-byte count, 2 bytes of padding,
 * and four 4-byte coordinates. The union rounds to 24 at 8-byte alignment.
 * The 4-byte tag is at 24; rounding 28 to alignment 8 gives 32 bytes. */
_Static_assert(sizeof(void *) == 8, "Win64 pointers");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag offset");
enum { xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeErr = 0x0010,
       xltypeMulti = 0x0040, xltypeInt = 0x0800, xlbitXLFree = 0x1000,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
typedef int (WINAPI *excel12_fn)(int, int, XLOPER12 **, XLOPER12 *);
#endif

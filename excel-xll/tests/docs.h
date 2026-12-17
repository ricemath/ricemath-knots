/* The documentation check of the XLL harness (docs.c). */
#ifndef RICEMATH_KNOTS_XLL_TESTS_DOCS_H
#define RICEMATH_KNOTS_XLL_TESTS_DOCS_H

#include "xll_abi.h"
#include <minwindef.h>

/* Compare docs/excel-xll.md with the loaded XLL; return the number of faults. */
unsigned docs_check(HMODULE module, XLOPER12 *input);

#endif

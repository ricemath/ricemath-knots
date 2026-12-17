      *> rm_knots_poly2. :P:-COEFF (a + 33, b + 13) is the coefficient of
      *> v^a z^b, with a from -32 to 31 and b from -12 to 19.
       01 :P:.
           05 :P:-V                 OCCURS 64.
               10 :P:-COEFF         USAGE BINARY-DOUBLE OCCURS 32.

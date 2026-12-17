      *> rm_knots_laurent. Use: COPY RMKLAU REPLACING ==:P:== BY ==NAME==.
      *> :P:-COEFF (k) is the coefficient of t^(low + k - 1).
       01 :P:.
           05 :P:-LOW               USAGE BINARY-LONG.
           05 :P:-LEN               USAGE BINARY-LONG UNSIGNED.
           05 :P:-COEFF             USAGE BINARY-DOUBLE OCCURS 128.

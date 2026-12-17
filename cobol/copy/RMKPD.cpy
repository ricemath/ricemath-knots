      *> rm_knots_pd. :P:-LABEL (i, j) is label j (1 to 4) of crossing i.
      *> Labels are 1 to 2n, so they fit in one byte. :P:-SIGN is output only.
       01 :P:.
           05 :P:-COUNT             USAGE BINARY-LONG UNSIGNED.
           05 :P:-CROSSING          OCCURS 64.
               10 :P:-LABEL         USAGE BINARY-CHAR UNSIGNED
                                    OCCURS 4.
           05 :P:-SIGN              USAGE BINARY-CHAR OCCURS 64.

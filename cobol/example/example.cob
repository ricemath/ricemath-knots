      *> Example of the COBOL binding: a trefoil from a braid, three
      *> questions about it, then a wrong diagram and its error.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMKCONST.
       COPY RMKPD REPLACING ==:P:== BY ==PD==.
       COPY RMKBRAID REPLACING ==:P:== BY ==BR==.
       COPY RMKLAU REPLACING ==:P:== BY ==JONES==.
       COPY RMKDET REPLACING ==:P:== BY ==DET==.
       01 NUL                       USAGE POINTER VALUE NULL.
       01 ST                        USAGE BINARY-LONG.
       01 KIND                      USAGE BINARY-LONG.
       01 DETERMINANT               USAGE BINARY-DOUBLE UNSIGNED.
       01 COMPONENTS                USAGE BINARY-C-LONG UNSIGNED.
       01 I                         PIC 9(4).
       01 SHOW-N                    PIC -(9)9.
       01 SHOW-U                    PIC Z(9)9.
       PROCEDURE DIVISION.
       MAIN.
      *> The closure of the braid s1 s1 s1 is the trefoil knot.
           MOVE 2 TO BR-STRANDS
           MOVE 3 TO BR-LEN
           MOVE 1 TO BR-LETTER (1) BR-LETTER (2) BR-LETTER (3)
           CALL "rm_knots_braid_closure" USING BY REFERENCE BR
               BY REFERENCE PD BY VALUE NUL RETURNING ST
           IF ST NOT = 0
               DISPLAY "closure failed"
               STOP RUN RETURNING 1
           END-IF
           CALL "rm_knots_knot_determinant" USING BY REFERENCE PD
               BY REFERENCE DETERMINANT BY VALUE NUL RETURNING ST
           MOVE DETERMINANT TO SHOW-U
           DISPLAY "determinant: " FUNCTION TRIM(SHOW-U)
           CALL "rm_knots_component_count" USING BY REFERENCE PD
               BY REFERENCE COMPONENTS BY VALUE NUL RETURNING ST
           MOVE COMPONENTS TO SHOW-U
           DISPLAY "components: " FUNCTION TRIM(SHOW-U)
           CALL "rm_knots_jones_polynomial" USING BY REFERENCE PD
               BY REFERENCE JONES BY VALUE NUL RETURNING ST
           MOVE JONES-LOW TO SHOW-N
           DISPLAY "jones: low=" FUNCTION TRIM(SHOW-N) " coeffs="
               NO ADVANCING
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > JONES-LEN
               MOVE JONES-COEFF (I) TO SHOW-N
               DISPLAY FUNCTION TRIM(SHOW-N) " " NO ADVANCING
           END-PERFORM
           DISPLAY SPACE
      *> A diagram with a wrong label gives an error, not a stop.
           MOVE 1 TO PD-COUNT
           MOVE 1 TO PD-LABEL (1, 1) PD-LABEL (1, 2)
               PD-LABEL (1, 3) PD-LABEL (1, 4)
           CALL "rm_knots_knot_determinant" USING BY REFERENCE PD
               BY REFERENCE DETERMINANT BY REFERENCE DET
               RETURNING ST
           CALL "rm_knots_error_kind" USING BY VALUE ST
               RETURNING KIND
           MOVE KIND TO SHOW-N
           DISPLAY "error kind: " FUNCTION TRIM(SHOW-N)
      *> The C library ends the text with NUL bytes: show spaces.
           INSPECT DET-FIELD REPLACING ALL X"00" BY SPACE
           DISPLAY "field: " FUNCTION TRIM(DET-FIELD)
           STOP RUN.

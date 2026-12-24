      *> Replays the cases of tests/fixtures/exact.tsv through the COBOL
      *> binding. cobol/tests/tsv2rec.py turns the file into fixed-width
      *> records; the environment variable RICEMATH_KNOTS_RECORDS names them.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RECS ASSIGN TO DYNAMIC REC-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS FS.
       DATA DIVISION.
       FILE SECTION.
       FD RECS.
       01 REC.
           05 FNAME                 PIC X(24).
           05 TOK                   PIC S9(19) SIGN LEADING SEPARATE
                                    OCCURS 3300.
       WORKING-STORAGE SECTION.
       COPY RMKCONST.
       COPY RMKPD REPLACING ==:P:== BY ==PD==.
       COPY RMKPD REPLACING ==:P:== BY ==PDO==.
       COPY RMKBRAID REPLACING ==:P:== BY ==B1==.
       COPY RMKBRAID REPLACING ==:P:== BY ==B2==.
       COPY RMKBRAID REPLACING ==:P:== BY ==BO==.
       COPY RMKLAU REPLACING ==:P:== BY ==LAU==.
       COPY RMKPOLY2 REPLACING ==:P:== BY ==HOM==.
       01 NUL                       USAGE POINTER VALUE NULL.
       01 REC-PATH                  PIC X(512).
       01 FS                        PIC XX.
       01 EOF-FLAG                  PIC 9 VALUE 0.
       01 NROWS                     PIC 9(6) VALUE 0.
       01 NSKIP                     PIC 9(6) VALUE 0.
       01 NREPLAYED                 PIC 9(6) VALUE 0.
       01 NFAIL                     PIC 9(6) VALUE 0.
       01 P                         PIC 9(5).
       01 I                         PIC 9(5).
       01 J                         PIC 9(5).
       01 K                         PIC 9(5).
       01 ERRK                      USAGE BINARY-LONG.
       01 KIND                      USAGE BINARY-LONG.
       01 ST                        USAGE BINARY-LONG.
       01 VAL                       USAGE BINARY-LONG.
       01 NUM                       USAGE BINARY-C-LONG UNSIGNED.
       01 NUM2                      USAGE BINARY-C-LONG UNSIGNED.
       01 MODULUS                   USAGE BINARY-LONG UNSIGNED.
       01 DETERMINANT               USAGE BINARY-DOUBLE UNSIGNED.
       01 LO                        USAGE BINARY-DOUBLE UNSIGNED.
       01 HI                        USAGE BINARY-DOUBLE UNSIGNED.
       01 NI                        PIC 9(5).
       01 IV                        USAGE BINARY-DOUBLE OCCURS 8.
       01 NOUT                        PIC 9(5).
       01 O                         USAGE BINARY-DOUBLE OCCURS 2100.
       01 OK                        PIC 9.
       01 VLO                       PIC S9(5).
       01 ZLO                       PIC S9(5).
       01 VN                        PIC 9(5).
       01 ZN                        PIC 9(5).
       01 NZ-A                      PIC 9(6).
       01 NZ-B                      PIC 9(6).
       01 EXPECT-LEN                PIC 9(5).
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT REC-PATH FROM ENVIRONMENT "RICEMATH_KNOTS_RECORDS"
           IF REC-PATH = SPACES
               DISPLAY "replay: RICEMATH_KNOTS_RECORDS is not set"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT RECS
           IF FS NOT = "00"
               DISPLAY "replay: cannot open " FUNCTION TRIM(REC-PATH)
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL EOF-FLAG = 1
               READ RECS
                   AT END MOVE 1 TO EOF-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE RECS
           DISPLAY "replay: " NROWS " rows, " NREPLAYED " replayed, "
               NSKIP " skipped, " NFAIL " failed"
           IF NFAIL > 0 OR NREPLAYED < 1000
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-ROW.
           ADD 1 TO NROWS
           IF FNAME = "skip"
               ADD 1 TO NSKIP
           ELSE
               PERFORM PARSE-ROW
               MOVE 1 TO OK
               PERFORM RUN-ROW
               ADD 1 TO NREPLAYED
               IF OK = 0
                   ADD 1 TO NFAIL
                   IF NFAIL <= 20
                       DISPLAY "FAIL " FUNCTION TRIM(FNAME) " " ST
                   END-IF
               END-IF
           END-IF.

       PARSE-ROW.
           MOVE TOK (1) TO ERRK
           MOVE TOK (2) TO PD-COUNT
           MOVE 3 TO P
           PERFORM VARYING I FROM 1 BY 1
               UNTIL I > PD-COUNT OR I > 64
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
                   MOVE TOK (P) TO PD-LABEL (I, J)
                   ADD 1 TO P
               END-PERFORM
           END-PERFORM
           MOVE TOK (P) TO B1-STRANDS
           MOVE TOK (P + 1) TO B1-LEN
           ADD 2 TO P
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > B1-LEN OR I > 64
               MOVE TOK (P) TO B1-LETTER (I)
               ADD 1 TO P
           END-PERFORM
           MOVE TOK (P) TO B2-STRANDS
           MOVE TOK (P + 1) TO B2-LEN
           ADD 2 TO P
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > B2-LEN OR I > 64
               MOVE TOK (P) TO B2-LETTER (I)
               ADD 1 TO P
           END-PERFORM
           MOVE TOK (P) TO NI
           ADD 1 TO P
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NI
               MOVE TOK (P) TO IV (I)
               ADD 1 TO P
           END-PERFORM
           MOVE TOK (P) TO NOUT
           ADD 1 TO P
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT
               MOVE TOK (P) TO O (I)
               ADD 1 TO P
           END-PERFORM.

       RUN-ROW.
           EVALUATE FUNCTION TRIM(FNAME)
           WHEN "component_count"
               CALL "rm_knots_component_count" USING BY REFERENCE PD
                   BY REFERENCE NUM BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND NUM NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "writhe"
               CALL "rm_knots_writhe" USING BY REFERENCE PD
                   BY REFERENCE VAL BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "seifert_circle_count"
               CALL "rm_knots_seifert_circle_count" USING
                   BY REFERENCE PD BY REFERENCE NUM BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND NUM NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "linking_number"
               MOVE IV (1) TO NUM
               MOVE IV (2) TO NUM2
               CALL "rm_knots_linking_number" USING BY REFERENCE PD
                   BY VALUE NUM BY VALUE NUM2 BY REFERENCE VAL
                   BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "is_alternating"
               CALL "rm_knots_is_alternating" USING BY REFERENCE PD
                   BY REFERENCE VAL BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "is_tricolorable"
               CALL "rm_knots_is_tricolorable" USING BY REFERENCE PD
                   BY REFERENCE VAL BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "knot_determinant"
               CALL "rm_knots_knot_determinant" USING BY REFERENCE PD
                   BY REFERENCE DETERMINANT BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND DETERMINANT NOT = O (1)
                   MOVE 0 TO OK
               END-IF
           WHEN "fox_coloring_count"
               MOVE IV (1) TO MODULUS
               CALL "rm_knots_fox_coloring_count" USING BY REFERENCE PD
                   BY VALUE MODULUS BY REFERENCE LO BY REFERENCE HI
                   BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND (HI NOT = 0 OR LO NOT = O (1))
                   MOVE 0 TO OK
               END-IF
           WHEN "exponent_sum"
               CALL "rm_knots_exponent_sum" USING BY REFERENCE B1
                   BY REFERENCE VAL BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "is_trivial_braid"
               CALL "rm_knots_is_trivial_braid" USING BY REFERENCE B1
                   BY REFERENCE VAL BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "braids_equal"
               CALL "rm_knots_braids_equal" USING BY REFERENCE B1
                   BY REFERENCE B2 BY REFERENCE VAL BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "sigma_compare"
               CALL "rm_knots_sigma_compare" USING BY REFERENCE B1
                   BY REFERENCE B2 BY REFERENCE VAL BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 AND VAL NOT = O (1) MOVE 0 TO OK END-IF
           WHEN "handle_reduce"
               CALL "rm_knots_handle_reduce" USING BY REFERENCE B1
                   BY REFERENCE BO BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-BRAID END-IF
           WHEN "braid_closure"
               CALL "rm_knots_braid_closure" USING BY REFERENCE B1
                   BY REFERENCE PDO BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-PD END-IF
           WHEN "mirror"
               CALL "rm_knots_mirror" USING BY REFERENCE PD
                   BY REFERENCE PDO BY VALUE NUL RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-PD END-IF
           WHEN "alexander_polynomial"
               CALL "rm_knots_alexander_polynomial" USING
                   BY REFERENCE PD BY REFERENCE LAU BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-LAURENT END-IF
           WHEN "conway_polynomial"
               CALL "rm_knots_conway_polynomial" USING
                   BY REFERENCE PD BY REFERENCE LAU BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-LAURENT END-IF
           WHEN "kauffman_bracket"
               CALL "rm_knots_kauffman_bracket" USING
                   BY REFERENCE PD BY REFERENCE LAU BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-LAURENT END-IF
           WHEN "jones_polynomial"
               CALL "rm_knots_jones_polynomial" USING
                   BY REFERENCE PD BY REFERENCE LAU BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-LAURENT END-IF
           WHEN "homfly_polynomial"
               CALL "rm_knots_homfly_polynomial" USING
                   BY REFERENCE PD BY REFERENCE HOM BY VALUE NUL
                   RETURNING ST
               PERFORM CHECK-STATUS
               IF ERRK = 0 PERFORM CMP-HOMFLY END-IF
           WHEN OTHER
               DISPLAY "replay: unknown function " FUNCTION TRIM(FNAME)
               MOVE 0 TO OK
           END-EVALUATE.

      *> The status must be 0 for a value, else its kind must be the
      *> expected one (the low byte; the position is in the upper bits).
       CHECK-STATUS.
           COMPUTE KIND = FUNCTION MOD(ST, 256)
           IF ERRK = 0
               IF ST NOT = 0 MOVE 0 TO OK END-IF
           ELSE
               IF KIND NOT = ERRK MOVE 0 TO OK END-IF
           END-IF.

       CMP-LAURENT.
           COMPUTE EXPECT-LEN = NOUT - 1
           IF LAU-LEN NOT = EXPECT-LEN
               MOVE 0 TO OK
           ELSE
               IF LAU-LEN > 0 AND LAU-LOW NOT = O (1)
                   MOVE 0 TO OK
               END-IF
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > LAU-LEN
                   IF LAU-COEFF (I) NOT = O (I + 1) MOVE 0 TO OK END-IF
               END-PERFORM
           END-IF.

       CMP-PD.
           IF PDO-COUNT NOT = O (1) OR NOUT NOT = 1 + 5 * PDO-COUNT
               MOVE 0 TO OK
           ELSE
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > PDO-COUNT
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
                       COMPUTE K = 2 + 5 * (I - 1) + J - 1
                       IF PDO-LABEL (I, J) NOT = O (K)
                           MOVE 0 TO OK
                       END-IF
                   END-PERFORM
                   COMPUTE K = 6 + 5 * (I - 1)
                   IF PDO-SIGN (I) NOT = O (K) MOVE 0 TO OK END-IF
               END-PERFORM
           END-IF.

       CMP-BRAID.
           IF NOUT NOT = 1 + BO-LEN OR BO-STRANDS NOT = O (1)
               MOVE 0 TO OK
           ELSE
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > BO-LEN
                   IF BO-LETTER (I) NOT = O (I + 1) MOVE 0 TO OK END-IF
               END-PERFORM
           END-IF.

      *> The expected values are vlo, zlo, vn, zn, then vn * zn
      *> coefficients row by row. Every listed coefficient must be in its
      *> place, and the table must hold no other nonzero coefficient.
       CMP-HOMFLY.
           MOVE O (1) TO VLO
           MOVE O (2) TO ZLO
           MOVE O (3) TO VN
           MOVE O (4) TO ZN
           IF NOUT NOT = 4 + VN * ZN
               MOVE 0 TO OK
           ELSE
               MOVE 0 TO NZ-A
               MOVE 0 TO NZ-B
               MOVE 4 TO K
               PERFORM VARYING I FROM 0 BY 1 UNTIL I >= VN
                   PERFORM VARYING J FROM 0 BY 1 UNTIL J >= ZN
                       ADD 1 TO K
                       IF HOM-COEFF (VLO + I + 33, ZLO + J + 13)
                           NOT = O (K)
                           MOVE 0 TO OK
                       END-IF
                       IF O (K) NOT = 0 ADD 1 TO NZ-A END-IF
                   END-PERFORM
               END-PERFORM
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 64
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > 32
                       IF HOM-COEFF (I, J) NOT = 0 ADD 1 TO NZ-B END-IF
                   END-PERFORM
               END-PERFORM
               IF NZ-A NOT = NZ-B MOVE 0 TO OK END-IF
           END-IF.

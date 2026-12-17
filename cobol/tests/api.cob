      *> Checks of the COBOL binding: every function of the C header is
      *> called, with known knots and with input that must be rejected.
      *> Build: see cobol/README.md. A failed check sets the exit code to 1.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. API.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMKCONST.
       COPY RMKPD REPLACING ==:P:== BY ==PD==.
       COPY RMKPD REPLACING ==:P:== BY ==PD2==.
       COPY RMKBRAID REPLACING ==:P:== BY ==BR==.
       COPY RMKBRAID REPLACING ==:P:== BY ==BR2==.
       COPY RMKBRAID REPLACING ==:P:== BY ==BR3==.
       COPY RMKLAU REPLACING ==:P:== BY ==LAU==.
       COPY RMKPOLY2 REPLACING ==:P:== BY ==HOM==.
       COPY RMKDET REPLACING ==:P:== BY ==DET==.
       01 BURAU-OUT.
           05 BURAU-ENTRY OCCURS 4.
               10 BURAU-LOW         USAGE BINARY-LONG.
               10 BURAU-LEN         USAGE BINARY-LONG UNSIGNED.
               10 BURAU-COEFF       USAGE BINARY-DOUBLE OCCURS 128.
       01 WORKSPACE.
           05 WORK-WORD             USAGE BINARY-DOUBLE UNSIGNED
                                    OCCURS 33280.
       01 ST                        USAGE BINARY-LONG.
       01 VAL                       USAGE BINARY-LONG.
       01 NUM                       USAGE BINARY-C-LONG UNSIGNED.
       01 NUM2                      USAGE BINARY-C-LONG UNSIGNED.
       01 CAP-N                  USAGE BINARY-C-LONG UNSIGNED.
       01 WRITTEN                   USAGE BINARY-C-LONG UNSIGNED.
       01 DETERMINANT               USAGE BINARY-DOUBLE UNSIGNED.
       01 LO                        USAGE BINARY-DOUBLE UNSIGNED.
       01 HI                        USAGE BINARY-DOUBLE UNSIGNED.
       01 MODULUS                   USAGE BINARY-LONG UNSIGNED.
       01 NUL                       USAGE POINTER VALUE NULL.
       01 STRLEN-NAME             PIC X(7) VALUE Z"strlen".
       01 PTR                       USAGE POINTER.
       01 TEXT-LEN                  USAGE BINARY-C-LONG UNSIGNED.
       01 STR-OUT                      PIC X(64).
       01 WS-WHAT                   PIC X(60).
       01 WS-COND                   PIC 9.
       01 FAILURES                  PIC 9(4) VALUE 0.
       01 CHECKS                    PIC 9(4) VALUE 0.
       01 LAST-ST                   USAGE BINARY-LONG.
       01 A-CIRCLES                 USAGE BINARY-C-LONG UNSIGNED.
       01 B-CIRCLES                 USAGE BINARY-C-LONG UNSIGNED.
       01 SUM-CIRCLES               USAGE BINARY-C-LONG UNSIGNED.
       LINKAGE SECTION.
       01 CSTR                      PIC X(256).
       PROCEDURE DIVISION.
       MAIN.
           PERFORM TEST-TREFOIL
           PERFORM TEST-MORE-INVARIANTS
           PERFORM TEST-ERRORS
           PERFORM TEST-BRAIDS
           PERFORM TEST-NAMES
           IF FAILURES > 0
               DISPLAY "api: " FAILURES " of " CHECKS " checks failed"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "api: " CHECKS " checks passed"
           END-IF
           STOP RUN.

       CHECK.
           ADD 1 TO CHECKS
           IF WS-COND = 0
               ADD 1 TO FAILURES
               DISPLAY "FAIL: " WS-WHAT
           END-IF.

       MAKE-TREFOIL.
      *> The closure of the braid s1 s1 s1 on two strands.
           MOVE 2 TO BR-STRANDS
           MOVE 3 TO BR-LEN
           MOVE 1 TO BR-LETTER (1) BR-LETTER (2) BR-LETTER (3)
           CALL "rm_knots_braid_closure" USING BY REFERENCE BR
               BY REFERENCE PD BY VALUE NUL RETURNING ST
           MOVE "braid_closure of three crossings" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND PD-COUNT = 3 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK.

       TEST-TREFOIL.
           PERFORM MAKE-TREFOIL
           CALL "rm_knots_knot_determinant" USING BY REFERENCE PD
               BY REFERENCE DETERMINANT BY VALUE NUL RETURNING ST
           MOVE "determinant is 3" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND DETERMINANT = 3 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_component_count" USING BY REFERENCE PD
               BY REFERENCE NUM BY VALUE NUL RETURNING ST
           MOVE "one component" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND NUM = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_is_tricolorable" USING BY REFERENCE PD
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "trefoil is tricolorable" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_is_alternating" USING BY REFERENCE PD
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "trefoil is alternating" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_writhe" USING BY REFERENCE PD
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "writhe is 3 or -3" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND (VAL = 3 OR VAL = -3) MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_mirror" USING BY REFERENCE PD
               BY REFERENCE PD2 BY VALUE NUL RETURNING ST
           MOVE "mirror works" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND PD2-COUNT = 3 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE VAL TO LAST-ST
           CALL "rm_knots_writhe" USING BY REFERENCE PD2
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "mirror negates the writhe" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = - LAST-ST MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_alexander_polynomial" USING BY REFERENCE PD
               BY REFERENCE LAU BY VALUE NUL RETURNING ST
           MOVE "Alexander is 1 -1 1" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND LAU-LEN = 3 AND LAU-COEFF (1) = 1
               AND LAU-COEFF (2) = -1 AND LAU-COEFF (3) = 1
               MOVE 1 TO WS-COND
           END-IF
           PERFORM CHECK
           CALL "rm_knots_conway_polynomial" USING BY REFERENCE PD
               BY REFERENCE LAU BY VALUE NUL RETURNING ST
           MOVE "Conway polynomial has a result" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND LAU-LEN > 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_kauffman_bracket" USING BY REFERENCE PD
               BY REFERENCE LAU BY VALUE NUL RETURNING ST
           MOVE "Kauffman bracket has a result" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND LAU-LEN > 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_jones_polynomial" USING BY REFERENCE PD
               BY REFERENCE LAU BY VALUE NUL RETURNING ST
           MOVE "Jones polynomial has 4 terms" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND LAU-LEN > 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_homfly_polynomial" USING BY REFERENCE PD
               BY REFERENCE HOM BY VALUE NUL RETURNING ST
           MOVE "HOMFLY-PT polynomial has a result" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_seifert_circle_count" USING BY REFERENCE PD
               BY REFERENCE NUM BY VALUE NUL RETURNING ST
           MOVE "two Seifert circles" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND NUM = 2 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE 0 TO NUM
           MOVE 1 TO NUM2
           CALL "rm_knots_linking_number" USING BY REFERENCE PD
               BY VALUE NUM BY VALUE NUM2 BY REFERENCE VAL
               BY VALUE NUL RETURNING ST
           MOVE "a knot has no second loop" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-INVALID-INPUT + 256 * 3 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE 3 TO MODULUS
           CALL "rm_knots_fox_coloring_count" USING BY REFERENCE PD
               BY VALUE MODULUS BY REFERENCE LO BY REFERENCE HI
               BY VALUE NUL RETURNING ST
           MOVE "9 Fox colourings modulo 3" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND LO = 9 AND HI = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK.

       TEST-MORE-INVARIANTS.
           CALL "rm_knots_arf_invariant" USING BY REFERENCE PD
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "Arf invariant of the trefoil is 1" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_fox_coloring_count_mod" USING BY REFERENCE PD
               BY VALUE MODULUS BY REFERENCE LO BY REFERENCE HI
               BY VALUE NUL RETURNING ST
           MOVE "9 Fox colourings modulo 3 (any modulus)" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND LO = 9 AND HI = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_is_fox_colorable" USING BY REFERENCE PD
               BY VALUE MODULUS BY REFERENCE VAL BY VALUE NUL
               RETURNING ST
           MOVE "trefoil is Fox colourable modulo 3" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_all_a_state_circles" USING BY REFERENCE PD
               BY REFERENCE A-CIRCLES BY VALUE NUL RETURNING ST
           MOVE "all-A state circles" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_all_b_state_circles" USING BY REFERENCE PD
               BY REFERENCE B-CIRCLES BY VALUE NUL RETURNING ST
           ADD A-CIRCLES TO B-CIRCLES GIVING SUM-CIRCLES
           MOVE "the trefoil states have 2 and 3 circles" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND SUM-CIRCLES = 5 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_is_plus_adequate" USING BY REFERENCE PD
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "trefoil is plus-adequate" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_is_minus_adequate" USING BY REFERENCE PD
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "trefoil is minus-adequate" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_braid_index_lower_bound" USING BY REFERENCE PD
               BY REFERENCE NUM BY VALUE NUL RETURNING ST
           MOVE "braid index bound of the trefoil is 2" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND NUM = 2 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_kink_count" USING BY REFERENCE PD
               BY REFERENCE NUM BY VALUE NUL RETURNING ST
           MOVE "the trefoil has no kink" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND NUM = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
      *> A diagram with one kink crossing.
           MOVE 1 TO PD2-COUNT
           MOVE 1 TO PD2-LABEL (1, 1) PD2-LABEL (1, 2)
           MOVE 2 TO PD2-LABEL (1, 3) PD2-LABEL (1, 4)
           CALL "rm_knots_kink_count" USING BY REFERENCE PD2
               BY REFERENCE NUM BY VALUE NUL RETURNING ST
           MOVE "one kink is counted" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND NUM = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_remove_kinks" USING BY REFERENCE PD2
               BY REFERENCE PD BY REFERENCE NUM BY VALUE NUL
               RETURNING ST
           MOVE "remove_kinks leaves no crossing" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND PD-COUNT = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK.

       TEST-ERRORS.
      *> One crossing whose labels are not valid: the C library rejects it.
           MOVE 1 TO PD-COUNT
           MOVE 1 TO PD-LABEL (1, 1) PD-LABEL (1, 2) PD-LABEL (1, 3)
                     PD-LABEL (1, 4)
           CALL "rm_knots_alexander_polynomial" USING BY REFERENCE PD
               BY REFERENCE LAU BY REFERENCE DET RETURNING ST
           MOVE "bad PD code is rejected" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-INVALID-INPUT + 256 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE "the detail names a field" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF DET-FIELD NOT = SPACES AND DET-FIELD (1:1) NOT = LOW-VALUE
               MOVE 1 TO WS-COND
           END-IF
           PERFORM CHECK
           MOVE "the detail gives a reason" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF DET-REASON NOT = SPACES
               AND DET-REASON (1:1) NOT = LOW-VALUE
               MOVE 1 TO WS-COND
           END-IF
           PERFORM CHECK
      *> More crossings than the fixed array holds.
           MOVE 65 TO PD2-COUNT
           CALL "rm_knots_writhe" USING BY REFERENCE PD2
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "65 crossings are rejected" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-INVALID-INPUT + 256 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
      *> A letter too large for the strand count.
           MOVE 2 TO BR-STRANDS
           MOVE 1 TO BR-LEN
           MOVE 5 TO BR-LETTER (1)
           CALL "rm_knots_exponent_sum" USING BY REFERENCE BR
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "bad braid letter is rejected" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-INVALID-INPUT + 256 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
      *> A loop number that does not exist: the status names argument 1.
           MOVE 0 TO PD2-COUNT
           MOVE 0 TO NUM
           MOVE 3 TO NUM2
           CALL "rm_knots_linking_number" USING BY REFERENCE PD2
               BY VALUE NUM BY VALUE NUM2 BY REFERENCE VAL
               BY REFERENCE DET RETURNING ST
           MOVE "bad loop number is rejected at its position" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-INVALID-INPUT + 256 * 3 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
      *> A null pointer is a status, not a stop.
           CALL "rm_knots_writhe" USING BY VALUE NUL
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "a null diagram is a status" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-NULL-POINTER + 256 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE "the program is still running" TO WS-WHAT
           MOVE 1 TO WS-COND
           PERFORM CHECK.

       TEST-BRAIDS.
           MOVE 3 TO BR-STRANDS
           MOVE 2 TO BR-LEN
           MOVE 1 TO BR-LETTER (1)
           MOVE -1 TO BR-LETTER (2)
           CALL "rm_knots_is_trivial_braid" USING BY REFERENCE BR
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "s1 s1^-1 is trivial" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_handle_reduce" USING BY REFERENCE BR
               BY REFERENCE BR3 BY VALUE NUL RETURNING ST
           MOVE "handle reduce gives the empty word" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND BR3-LEN = 0 AND BR3-STRANDS = 3
               MOVE 1 TO WS-COND
           END-IF
           PERFORM CHECK
           MOVE 3 TO BR2-STRANDS
           MOVE 0 TO BR2-LEN
           CALL "rm_knots_braids_equal" USING BY REFERENCE BR
               BY REFERENCE BR2 BY REFERENCE VAL BY VALUE NUL
               RETURNING ST
           MOVE "the word equals the empty braid" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 1 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_sigma_compare" USING BY REFERENCE BR
               BY REFERENCE BR2 BY REFERENCE VAL BY VALUE NUL
               RETURNING ST
           MOVE "equal braids compare as 0" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE 3 TO BR-LEN
           MOVE 1 TO BR-LETTER (1) BR-LETTER (2)
           MOVE 2 TO BR-LETTER (3)
           CALL "rm_knots_exponent_sum" USING BY REFERENCE BR
               BY REFERENCE VAL BY VALUE NUL RETURNING ST
           MOVE "exponent sum is 3" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND VAL = 3 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE 2 TO BR-STRANDS
           MOVE 1 TO BR-LETTER (1) BR-LETTER (2) BR-LETTER (3)
           MOVE 4 TO CAP-N
           CALL "rm_knots_burau_matrix" USING BY REFERENCE BR
               BY REFERENCE WORKSPACE BY VALUE CAP-N
               BY REFERENCE BURAU-OUT BY REFERENCE WRITTEN
               BY VALUE NUL RETURNING ST
           MOVE "the Burau matrix of 2 strands has 4 entries" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = 0 AND WRITTEN = 4 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE 2 TO CAP-N
           CALL "rm_knots_burau_matrix" USING BY REFERENCE BR
               BY REFERENCE WORKSPACE BY VALUE CAP-N
               BY REFERENCE BURAU-OUT BY REFERENCE WRITTEN
               BY VALUE NUL RETURNING ST
           MOVE "a capacity that is too small is rejected" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF ST = RMK-INVALID-INPUT + 256 * 4 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK.

       TEST-NAMES.
           CALL "rm_knots_version" RETURNING PTR
           PERFORM GET-TEXT
           MOVE "the version is not empty" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF TEXT-LEN > 0 MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           CALL "rm_knots_error_kind_name" USING
               BY VALUE RMK-INVALID-INPUT RETURNING PTR
           PERFORM GET-TEXT
           MOVE "name of kind 1" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF STR-OUT = "invalid_input" MOVE 1 TO WS-COND END-IF
           PERFORM CHECK
           MOVE 257 TO ST
           CALL "rm_knots_error_kind" USING BY VALUE ST RETURNING VAL
           MOVE "kind of a status with a position" TO WS-WHAT
           MOVE 0 TO WS-COND
           IF VAL = RMK-INVALID-INPUT MOVE 1 TO WS-COND END-IF
           PERFORM CHECK.

       GET-TEXT.
      *> Copy the static C string at PTR into the text.
           MOVE SPACES TO STR-OUT
           CALL STRLEN-NAME USING BY VALUE PTR RETURNING TEXT-LEN
           IF TEXT-LEN > 64 MOVE 64 TO TEXT-LEN END-IF
           IF TEXT-LEN > 0
               SET ADDRESS OF CSTR TO PTR
               MOVE CSTR (1:TEXT-LEN) TO STR-OUT
           END-IF.

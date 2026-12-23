package com.ricemath.knots;

/** Input that the library rejects gives a Java exception, and the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Run the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        PdCode bad = PdCode.of(new int[][] {{1, 2, 3, 9}});
        KnotsException e = null;
        try {
            Knots.writhe(bad);
        } catch (KnotsException caught) {
            e = caught;
        }
        check(e != null, "no exception for a bad diagram");
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        check(!e.field().isEmpty() && !e.reason().isEmpty(), "field and reason");
        check(e.argument() == 0, "argument " + e.argument());
        System.out.println(e.getMessage());

        PdCode trefoil = PdCode.of(new int[][] {{1, 5, 2, 4}, {3, 1, 4, 6}, {5, 3, 6, 2}});
        try {
            Knots.linkingNumber(trefoil, 0, 7);
            check(false, "no exception for a bad component");
        } catch (KnotsException caught) {
            check(caught.kind() == ErrorKind.INVALID_INPUT && caught.field().equals("j"), caught.getMessage());
        }
        try {
            Knots.exponentSum(new Braid(99, new int[] {1}));
            check(false, "no exception for 99 strands");
        } catch (KnotsException caught) {
            check(caught.kind() == ErrorKind.INVALID_INPUT, caught.getMessage());
        }
        try {
            Knots.isFoxColorable(trefoil, -1);
            check(false, "no exception for a negative modulus");
        } catch (KnotsException caught) {
            check(caught.kind() == ErrorKind.INVALID_INPUT, caught.getMessage());
        }
        check(Knots.writhe(trefoil) != 0, "the process still works after errors");
        check(!Knots.version().isEmpty(), "version");
        System.out.println("ErrorTest ok");
    }
}

package com.ricemath.knots;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.math.BigInteger;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Exact knot and braid invariants. Each method calls one function of the C library. Each call has
 * its own confined arena, so no memory stays after the call and the methods are safe to call from
 * more than one thread.
 */
@SuppressWarnings("restricted")
public final class Knots {
    private static final int DETAIL_SIZE = 208;
    private static final int PD_SIZE = 324;
    private static final int BRAID_SIZE = 72;
    private static final int LAURENT_SIZE = 1032;
    private static final int POLY2_SIZE = 64 * 32 * 8;
    private static final int WORKSPACE_WORDS = 33280;
    private static final int MAX_LETTERS = 64;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Knots() {
    }

    private static final class Library {
        static final SymbolLookup LOOKUP = Loader.load();
        static final Linker LINKER = Linker.nativeLinker();

        private Library() {
        }
    }

    private static MethodHandle handle(String name, String signature) {
        return HANDLES.computeIfAbsent(name, key -> {
            ValueLayout[] args = new ValueLayout[signature.length()];
            for (int k = 0; k < args.length; k++) {
                args[k] = switch (signature.charAt(k)) {
                    case 'i' -> ValueLayout.JAVA_INT;
                    case 'l' -> ValueLayout.JAVA_LONG;
                    default -> ValueLayout.ADDRESS;
                };
            }
            MemorySegment symbol = Library.LOOKUP.find("rm_knots_" + key)
                .orElseThrow(() -> new UnsatisfiedLinkError("The library has no function rm_knots_" + key));
            return Library.LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
        });
    }

    /** One call: a confined arena and an error detail. */
    private static final class Call implements AutoCloseable {
        private final Arena arena = Arena.ofConfined();
        private final MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);

        MemorySegment alloc(long size) {
            return arena.allocate(size, 8);
        }

        /** Call the function with the arguments and the detail; throw on a nonzero status. */
        void run(String name, String signature, Object... args) {
            Object[] all = new Object[args.length + 1];
            System.arraycopy(args, 0, all, 0, args.length);
            all[args.length] = detail;
            int status;
            try {
                status = (int) handle(name, signature + "p").invokeWithArguments(all);
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable e) {
                throw new IllegalStateException(e);
            }
            if (status != 0) {
                throw KnotsException.of(status, detail);
            }
        }

        MemorySegment pd(PdCode code) {
            int[][] crossings = code.crossings();
            if (crossings == null || crossings.length > 64) {
                throw new KnotsException(ErrorKind.INVALID_INPUT, "crossings", "there are more than 64 crossings");
            }
            MemorySegment seg = alloc(PD_SIZE);
            seg.set(ValueLayout.JAVA_INT, 0, crossings.length);
            for (int i = 0; i < crossings.length; i++) {
                if (crossings[i] == null || crossings[i].length != 4) {
                    throw new KnotsException(ErrorKind.INVALID_INPUT, "pd", "a crossing needs four labels");
                }
                for (int j = 0; j < 4; j++) {
                    int label = crossings[i][j];
                    if (label < 0 || label > 255) {
                        throw new KnotsException(ErrorKind.INVALID_INPUT, "pd", "a label is outside 0 to 255");
                    }
                    seg.set(ValueLayout.JAVA_BYTE, 4 + 4L * i + j, (byte) label);
                }
            }
            return seg;
        }

        MemorySegment braid(Braid word) {
            int[] letters = word.letters();
            if (letters == null || letters.length > MAX_LETTERS || word.strands() < 0) {
                throw new KnotsException(ErrorKind.INVALID_INPUT, "letters", "the braid has more than 64 letters");
            }
            MemorySegment seg = alloc(BRAID_SIZE);
            seg.set(ValueLayout.JAVA_INT, 0, word.strands());
            seg.set(ValueLayout.JAVA_INT, 4, letters.length);
            for (int i = 0; i < letters.length; i++) {
                if (letters[i] < -128 || letters[i] > 127) {
                    throw new KnotsException(ErrorKind.INVALID_INPUT, "b", "a letter is outside -128 to 127");
                }
                seg.set(ValueLayout.JAVA_BYTE, 8 + i, (byte) letters[i]);
            }
            return seg;
        }

        @Override
        public void close() {
            arena.close();
        }
    }

    private static PdCode readPd(MemorySegment seg) {
        int count = seg.get(ValueLayout.JAVA_INT, 0);
        int[][] crossings = new int[count][4];
        int[] signs = new int[count];
        for (int i = 0; i < count; i++) {
            for (int j = 0; j < 4; j++) {
                crossings[i][j] = Byte.toUnsignedInt(seg.get(ValueLayout.JAVA_BYTE, 4 + 4L * i + j));
            }
            signs[i] = seg.get(ValueLayout.JAVA_BYTE, 260 + i);
        }
        return new PdCode(crossings, signs);
    }

    private static Laurent readLaurent(MemorySegment seg, long offset) {
        int low = seg.get(ValueLayout.JAVA_INT, offset);
        int len = seg.get(ValueLayout.JAVA_INT, offset + 4);
        long[] coeffs = new long[len];
        for (int k = 0; k < len; k++) {
            coeffs[k] = seg.get(ValueLayout.JAVA_LONG, offset + 8 + 8L * k);
        }
        return new Laurent(low, coeffs);
    }

    private static long index(long value, String name) {
        if (value < 0) {
            throw new KnotsException(ErrorKind.INVALID_INPUT, name, "the number is negative");
        }
        return value;
    }

    private static BigInteger unsigned(long low, long high) {
        BigInteger lo = new BigInteger(Long.toUnsignedString(low));
        BigInteger hi = new BigInteger(Long.toUnsignedString(high));
        return hi.shiftLeft(64).or(lo);
    }

    private static Laurent laurentOfPd(String name, PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(LAURENT_SIZE);
            call.run(name, "pp", call.pd(pd), out);
            return readLaurent(out, 0);
        }
    }

    private static int intOfPd(String name, PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run(name, "pp", call.pd(pd), out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    private static long sizeOfPd(String name, PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run(name, "pp", call.pd(pd), out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private static int intOfBraid(String name, Braid b) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run(name, "pp", call.braid(b), out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    private static int intOfTwoBraids(String name, Braid a, Braid b) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run(name, "ppp", call.braid(a), call.braid(b), out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    private static int unsigned32(long value, String name) {
        if (value < 0 || value > 0xFFFFFFFFL) {
            throw new KnotsException(ErrorKind.INVALID_INPUT, name, "the number is outside 0 to 4294967295");
        }
        return (int) value;
    }

    private static BigInteger foxOf(String name, PdCode pd, long modulus) {
        int n = unsigned32(modulus, name.endsWith("_mod") ? "n" : "p");
        try (Call call = new Call()) {
            MemorySegment lo = call.alloc(8);
            MemorySegment hi = call.alloc(8);
            call.run(name, "pipp", call.pd(pd), n, lo, hi);
            return unsigned(lo.get(ValueLayout.JAVA_LONG, 0), hi.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Return the version of the core library.
     *
     * @return the version text
     */
    public static String version() {
        try {
            MemorySegment symbol = Library.LOOKUP.find("rm_knots_version")
                .orElseThrow(() -> new UnsatisfiedLinkError("The library has no function rm_knots_version"));
            MethodHandle h = Library.LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.ADDRESS));
            MemorySegment text = (MemorySegment) h.invokeExact();
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    /**
     * Alexander polynomial in t.
     *
     * @param pd the diagram, up to the crossing limit of the function
     * @return the polynomial
     */
    public static Laurent alexanderPolynomial(PdCode pd) {
        return laurentOfPd("alexander_polynomial", pd);
    }

    /**
     * Conway polynomial in z.
     *
     * @param pd the diagram
     * @return the polynomial
     */
    public static Laurent conwayPolynomial(PdCode pd) {
        return laurentOfPd("conway_polynomial", pd);
    }

    /**
     * Knot determinant.
     *
     * @param pd the diagram
     * @return the determinant, never negative
     */
    public static BigInteger knotDeterminant(PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run("knot_determinant", "pp", call.pd(pd), out);
            return new BigInteger(Long.toUnsignedString(out.get(ValueLayout.JAVA_LONG, 0)));
        }
    }

    /**
     * Kauffman bracket in A.
     *
     * @param pd the diagram
     * @return the polynomial
     */
    public static Laurent kauffmanBracket(PdCode pd) {
        return laurentOfPd("kauffman_bracket", pd);
    }

    /**
     * Jones polynomial in t^(1/2).
     *
     * @param pd the diagram
     * @return the polynomial
     */
    public static Laurent jonesPolynomial(PdCode pd) {
        return laurentOfPd("jones_polynomial", pd);
    }

    /**
     * Test for a nonconstant 3-colouring.
     *
     * @param pd the diagram
     * @return true when the diagram has one
     */
    public static boolean isTricolorable(PdCode pd) {
        return intOfPd("is_tricolorable", pd) != 0;
    }

    /**
     * Reduce the handles of a braid.
     *
     * @param b the braid
     * @return the handle-reduced braid
     */
    public static Braid handleReduce(Braid b) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(BRAID_SIZE);
            call.run("handle_reduce", "pp", call.braid(b), out);
            int len = out.get(ValueLayout.JAVA_INT, 4);
            int[] letters = new int[len];
            for (int i = 0; i < len; i++) {
                letters[i] = out.get(ValueLayout.JAVA_BYTE, 8 + i);
            }
            return new Braid(out.get(ValueLayout.JAVA_INT, 0), letters);
        }
    }

    /**
     * Test whether a braid is the identity.
     *
     * @param b the braid
     * @return true when it is
     */
    public static boolean isTrivialBraid(Braid b) {
        return intOfBraid("is_trivial_braid", b) != 0;
    }

    /**
     * Test whether two braids are equal.
     *
     * @param a the first braid
     * @param b the second braid
     * @return true when they are equal
     */
    public static boolean braidsEqual(Braid a, Braid b) {
        return intOfTwoBraids("braids_equal", a, b) != 0;
    }

    /**
     * Compare two braids in the Dehornoy order.
     *
     * @param a the first braid
     * @param b the second braid
     * @return -1, 0 or 1
     */
    public static int sigmaCompare(Braid a, Braid b) {
        return intOfTwoBraids("sigma_compare", a, b);
    }

    /**
     * Count the Fox colourings modulo a prime p below 65536.
     *
     * @param pd the diagram
     * @param p the prime, from 0 to 4294967295
     * @return the number of colourings
     */
    public static BigInteger foxColoringCount(PdCode pd, long p) {
        return foxOf("fox_coloring_count", pd, p);
    }

    /**
     * HOMFLY-PT polynomial in v and z.
     *
     * @param pd the diagram
     * @return the polynomial
     */
    public static Poly2 homflyPolynomial(PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(POLY2_SIZE);
            call.run("homfly_polynomial", "pp", call.pd(pd), out);
            long[][] table = new long[64][32];
            for (int a = 0; a < 64; a++) {
                for (int b = 0; b < 32; b++) {
                    table[a][b] = out.get(ValueLayout.JAVA_LONG, 8L * (a * 32 + b));
                }
            }
            return new Poly2(table);
        }
    }

    /**
     * Count the components.
     *
     * @param pd the diagram
     * @return the number of components
     */
    public static long componentCount(PdCode pd) {
        return sizeOfPd("component_count", pd);
    }

    /**
     * The writhe: the sum of the crossing signs.
     *
     * @param pd the diagram
     * @return the writhe
     */
    public static int writhe(PdCode pd) {
        return intOfPd("writhe", pd);
    }

    /**
     * The linking number of two components.
     *
     * @param pd the diagram
     * @param i the index of the first component
     * @param j the index of the second component
     * @return the linking number
     */
    public static int linkingNumber(PdCode pd, long i, long j) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run("linking_number", "pllp", call.pd(pd), index(i, "i"), index(j, "j"), out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Mirror the diagram.
     *
     * @param pd the diagram
     * @return the mirror image
     */
    public static PdCode mirror(PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(PD_SIZE);
            call.run("mirror", "pp", call.pd(pd), out);
            return readPd(out);
        }
    }

    /**
     * Count the Seifert circles.
     *
     * @param pd the diagram
     * @return the number of circles
     */
    public static long seifertCircleCount(PdCode pd) {
        return sizeOfPd("seifert_circle_count", pd);
    }

    /**
     * Test whether the diagram is alternating.
     *
     * @param pd the diagram
     * @return true when it is
     */
    public static boolean isAlternating(PdCode pd) {
        return intOfPd("is_alternating", pd) != 0;
    }

    /**
     * Close the braid.
     *
     * @param b the braid
     * @return the diagram of the closure
     */
    public static PdCode braidClosure(Braid b) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(PD_SIZE);
            call.run("braid_closure", "pp", call.braid(b), out);
            return readPd(out);
        }
    }

    /**
     * Sum the braid exponents.
     *
     * @param b the braid
     * @return the sum
     */
    public static int exponentSum(Braid b) {
        return intOfBraid("exponent_sum", b);
    }

    /**
     * Arf invariant of a knot.
     *
     * @param pd the diagram
     * @return 0 or 1
     */
    public static int arfInvariant(PdCode pd) {
        return intOfPd("arf_invariant", pd);
    }

    /**
     * Count the Fox colourings modulo n.
     *
     * @param pd the diagram
     * @param n the modulus, from 0 to 4294967295
     * @return the number of colourings
     */
    public static BigInteger foxColoringCountMod(PdCode pd, long n) {
        return foxOf("fox_coloring_count_mod", pd, n);
    }

    /**
     * Test whether the diagram has a nonconstant Fox colouring modulo n.
     *
     * @param pd the diagram
     * @param modulus the modulus, from 0 to 4294967295
     * @return true when it has one
     */
    public static boolean isFoxColorable(PdCode pd, long modulus) {
        int n = unsigned32(modulus, "n");
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(8);
            call.run("is_fox_colorable", "pip", call.pd(pd), n, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Burau matrix of a braid.
     *
     * @param b the braid
     * @return the entries, row by row; strands times strands of them
     */
    public static List<Laurent> burauMatrix(Braid b) {
        try (Call call = new Call()) {
            int count = b.strands() * b.strands();
            MemorySegment work = call.alloc(8L * WORKSPACE_WORDS);
            MemorySegment out = call.alloc((long) LAURENT_SIZE * Math.max(count, 1));
            MemorySegment written = call.alloc(8);
            call.run("burau_matrix", "pplpp", call.braid(b), work, (long) count, out, written);
            int n = (int) written.get(ValueLayout.JAVA_LONG, 0);
            Laurent[] entries = new Laurent[n];
            for (int k = 0; k < n; k++) {
                entries[k] = readLaurent(out, (long) LAURENT_SIZE * k);
            }
            return List.of(entries);
        }
    }

    /**
     * Count the circles of the all-A state.
     *
     * @param pd the diagram
     * @return the number of circles
     */
    public static long allAStateCircles(PdCode pd) {
        return sizeOfPd("all_a_state_circles", pd);
    }

    /**
     * Count the circles of the all-B state.
     *
     * @param pd the diagram
     * @return the number of circles
     */
    public static long allBStateCircles(PdCode pd) {
        return sizeOfPd("all_b_state_circles", pd);
    }

    /**
     * Test plus-adequacy of the diagram.
     *
     * @param pd the diagram
     * @return true when it is plus-adequate
     */
    public static boolean isPlusAdequate(PdCode pd) {
        return intOfPd("is_plus_adequate", pd) != 0;
    }

    /**
     * Test minus-adequacy of the diagram.
     *
     * @param pd the diagram
     * @return true when it is minus-adequate
     */
    public static boolean isMinusAdequate(PdCode pd) {
        return intOfPd("is_minus_adequate", pd) != 0;
    }

    /**
     * Lower bound of the braid index.
     *
     * @param pd the diagram
     * @return the bound
     */
    public static long braidIndexLowerBound(PdCode pd) {
        return sizeOfPd("braid_index_lower_bound", pd);
    }

    /**
     * Count the Reidemeister I kinks.
     *
     * @param pd the diagram
     * @return the number of kinks
     */
    public static long kinkCount(PdCode pd) {
        return sizeOfPd("kink_count", pd);
    }

    /**
     * Remove every kink.
     *
     * @param pd the diagram
     * @return the diagram and the number of circles that were dropped
     */
    public static RemovedKinks removeKinks(PdCode pd) {
        try (Call call = new Call()) {
            MemorySegment out = call.alloc(PD_SIZE);
            MemorySegment circles = call.alloc(8);
            call.run("remove_kinks", "ppp", call.pd(pd), out, circles);
            return new RemovedKinks(readPd(out), circles.get(ValueLayout.JAVA_LONG, 0));
        }
    }
}

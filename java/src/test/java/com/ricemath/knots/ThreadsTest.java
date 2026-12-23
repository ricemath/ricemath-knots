package com.ricemath.knots;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Four threads call the same methods at the same time and get the same results. */
public final class ThreadsTest {
    private ThreadsTest() {
    }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        PdCode trefoil = PdCode.of(new int[][] {{1, 5, 2, 4}, {3, 1, 4, 6}, {5, 3, 6, 2}});
        Laurent expected = Knots.alexanderPolynomial(trefoil);
        ExecutorService pool = Executors.newFixedThreadPool(4);
        try {
            List<Future<Boolean>> results = new ArrayList<>();
            for (int t = 0; t < 4; t++) {
                Callable<Boolean> job = () -> {
                    for (int k = 0; k < 500; k++) {
                        Laurent got = Knots.alexanderPolynomial(trefoil);
                        if (got.low() != expected.low() || !Arrays.equals(got.coeffs(), expected.coeffs())
                            || Knots.writhe(trefoil) != 3 && Knots.writhe(trefoil) != -3) {
                            return false;
                        }
                        try {
                            Knots.writhe(PdCode.of(new int[][] {{1, 2, 3, 9}}));
                            return false;
                        } catch (KnotsException e) {
                            if (e.kind() != ErrorKind.INVALID_INPUT) {
                                return false;
                            }
                        }
                    }
                    return true;
                };
                results.add(pool.submit(job));
            }
            for (Future<Boolean> f : results) {
                if (!f.get()) {
                    throw new AssertionError("a thread got a wrong result");
                }
            }
        } finally {
            pool.shutdown();
        }
        System.out.println("ThreadsTest ok");
    }
}

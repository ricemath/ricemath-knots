package com.ricemath.knots;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Collectors;

/** Replay of the repository fixtures: each Java result equals the fixture exactly. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static PdCode pd(String text) {
        if (text.equals("-")) {
            return PdCode.of(new int[0][]);
        }
        String[] parts = text.split(";");
        int[][] crossings = new int[parts.length][4];
        for (int i = 0; i < parts.length; i++) {
            String[] labels = parts[i].split(",");
            for (int j = 0; j < 4; j++) {
                crossings[i][j] = Integer.parseInt(labels[j]);
            }
        }
        return PdCode.of(crossings);
    }

    private static Braid braid(String text) {
        String[] parts = text.split(":", -1);
        String letters = parts.length > 1 ? parts[1] : "";
        int[] values = letters.isEmpty() ? new int[0]
            : java.util.Arrays.stream(letters.split(",")).mapToInt(Integer::parseInt).toArray();
        return new Braid(Integer.parseInt(parts[0]), values);
    }

    private static String laurent(Laurent p) {
        if (p.coeffs().length == 0) {
            return "";
        }
        StringBuilder sb = new StringBuilder().append(p.low());
        for (long c : p.coeffs()) {
            sb.append(';').append(c);
        }
        return sb.toString();
    }

    private static String pdText(PdCode p) {
        StringBuilder sb = new StringBuilder().append(p.crossings().length);
        for (int i = 0; i < p.crossings().length; i++) {
            for (int label : p.crossings()[i]) {
                sb.append(';').append(label);
            }
            sb.append(';').append(p.signs()[i]);
        }
        return sb.toString();
    }

    private static String homfly(Poly2 p) {
        int vlo = 64;
        int vhi = -1;
        int zlo = 32;
        int zhi = -1;
        for (int a = 0; a < 64; a++) {
            for (int b = 0; b < 32; b++) {
                if (p.coeffs()[a][b] != 0) {
                    vlo = Math.min(vlo, a);
                    vhi = Math.max(vhi, a);
                    zlo = Math.min(zlo, b);
                    zhi = Math.max(zhi, b);
                }
            }
        }
        if (vhi < 0) {
            return "0;0;1;1;0";
        }
        StringBuilder sb = new StringBuilder();
        sb.append(vlo - 32).append(';').append(zlo - 12).append(';').append(vhi - vlo + 1).append(';')
            .append(zhi - zlo + 1);
        for (int a = vlo; a <= vhi; a++) {
            for (int b = zlo; b <= zhi; b++) {
                sb.append(';').append(p.coeffs()[a][b]);
            }
        }
        return sb.toString();
    }

    private static String bool(boolean v) {
        return v ? "1" : "0";
    }

    private static String run(String fn, String[] row) {
        String pdText = row[2];
        String braidText = row[3];
        String[] ints = row[4].equals("-") ? new String[0] : row[4].split(";");
        switch (fn) {
            case "alexander_polynomial": return laurent(Knots.alexanderPolynomial(pd(pdText)));
            case "conway_polynomial": return laurent(Knots.conwayPolynomial(pd(pdText)));
            case "kauffman_bracket": return laurent(Knots.kauffmanBracket(pd(pdText)));
            case "jones_polynomial": return laurent(Knots.jonesPolynomial(pd(pdText)));
            case "knot_determinant": return Knots.knotDeterminant(pd(pdText)).toString();
            case "is_tricolorable": return bool(Knots.isTricolorable(pd(pdText)));
            case "is_alternating": return bool(Knots.isAlternating(pd(pdText)));
            case "is_plus_adequate": return bool(Knots.isPlusAdequate(pd(pdText)));
            case "is_minus_adequate": return bool(Knots.isMinusAdequate(pd(pdText)));
            case "component_count": return Long.toString(Knots.componentCount(pd(pdText)));
            case "seifert_circle_count": return Long.toString(Knots.seifertCircleCount(pd(pdText)));
            case "all_a_state_circles": return Long.toString(Knots.allAStateCircles(pd(pdText)));
            case "all_b_state_circles": return Long.toString(Knots.allBStateCircles(pd(pdText)));
            case "braid_index_lower_bound": return Long.toString(Knots.braidIndexLowerBound(pd(pdText)));
            case "kink_count": return Long.toString(Knots.kinkCount(pd(pdText)));
            case "writhe": return Integer.toString(Knots.writhe(pd(pdText)));
            case "arf_invariant": return Integer.toString(Knots.arfInvariant(pd(pdText)));
            case "linking_number":
                return Integer.toString(Knots.linkingNumber(pd(pdText), Long.parseLong(ints[0]), Long.parseLong(ints[1])));
            case "mirror": return pdText(Knots.mirror(pd(pdText)));
            case "homfly_polynomial": return homfly(Knots.homflyPolynomial(pd(pdText)));
            case "fox_coloring_count": return Knots.foxColoringCount(pd(pdText), Long.parseLong(ints[0])).toString();
            case "fox_coloring_count_mod":
                return Knots.foxColoringCountMod(pd(pdText), Long.parseLong(ints[0])).toString();
            case "remove_kinks": {
                RemovedKinks r = Knots.removeKinks(pd(pdText));
                return pdText(r.diagram()) + ";" + r.circles();
            }
            case "braid_closure": return pdText(Knots.braidClosure(braid(braidText)));
            case "exponent_sum": return Integer.toString(Knots.exponentSum(braid(braidText)));
            case "is_trivial_braid": return bool(Knots.isTrivialBraid(braid(braidText)));
            case "handle_reduce": {
                Braid b = Knots.handleReduce(braid(braidText));
                return b.strands() + b.toString().substring(0, 0)
                    + java.util.Arrays.stream(b.letters()).mapToObj(x -> ";" + x).collect(Collectors.joining());
            }
            case "braids_equal": {
                String[] two = braidText.split("\\|");
                return bool(Knots.braidsEqual(braid(two[0]), braid(two[1])));
            }
            case "sigma_compare": {
                String[] two = braidText.split("\\|");
                return Integer.toString(Knots.sigmaCompare(braid(two[0]), braid(two[1])));
            }
            default: return null;
        }
    }

    private static String replayFile(Path file, int[] counts) throws IOException {
        List<String> failures = new ArrayList<>();
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) {
                continue;
            }
            String[] row = line.split("\t", -1);
            String fn = row[0];
            String error = row[5];
            String got;
            try {
                got = run(fn, row);
                if (got == null) {
                    continue;
                }
                if (!error.equals("-")) {
                    failures.add(fn + " " + row[1] + ": expected error " + error + ", got " + got);
                    continue;
                }
            } catch (KnotsException e) {
                String want = e.kind() == ErrorKind.NO_VALUE ? "NoValue" : "InvalidInput:" + e.field();
                if (!want.equals(error)) {
                    failures.add(fn + " " + row[1] + ": expected " + error + ", got " + want);
                }
                counts[1]++;
                counts[0]++;
                continue;
            }
            counts[0]++;
            if (!got.equals(row[6])) {
                failures.add(fn + " " + row[1] + ": expected " + row[6] + ", got " + got);
            }
        }
        return failures.stream().limit(20).collect(Collectors.joining("\n"))
            + (failures.size() > 20 ? "\n... " + failures.size() + " failures" : "");
    }

    /**
     * Run the replay.
     *
     * @param args not used
     * @throws IOException when a fixture cannot be read
     */
    public static void main(String[] args) throws IOException {
        String base = System.getProperty("ricemath.tests", "tests");
        int[] counts = new int[2];
        StringBuilder failures = new StringBuilder();
        failures.append(replayFile(Path.of(base, "fixtures", "exact.tsv"), counts));
        try (var files = Files.list(Path.of(base, "data"))) {
            for (Path file : files.filter(f -> f.toString().endsWith(".tsv")).sorted().toList()) {
                failures.append(replayFile(file, counts));
            }
        }
        System.out.println("replay rows: " + counts[0] + ", error rows: " + counts[1]);
        if (counts[0] < 1000 || counts[1] == 0) {
            throw new AssertionError("too few rows replayed");
        }
        if (failures.length() > 0) {
            throw new AssertionError(failures.toString());
        }
        System.out.println("ReplayTest ok");
    }
}

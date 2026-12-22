package com.ricemath.knots;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Each function of the C header has a Java method or an entry in the exception list. */
public final class CoverageTest {
    private static final Set<String> EXCEPTIONS = Set.of("error_kind", "error_kind_name");

    private CoverageTest() {
    }

    private static String camel(String snake) {
        StringBuilder sb = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                sb.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return sb.toString();
    }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_knots.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("\\brm_knots_([a-z0-9_]+)\\(").matcher(header);
        int found = 0;
        StringBuilder missing = new StringBuilder();
        List<String> methods = Arrays.stream(Knots.class.getDeclaredMethods()).map(x -> x.getName()).toList();
        while (m.find()) {
            String name = m.group(1);
            found++;
            if (EXCEPTIONS.contains(name)) {
                if (!page.contains("`" + name + "`")) {
                    missing.append(name).append(": the exception is not explained in java/README.md\n");
                }
            } else if (!methods.contains(camel(name))) {
                missing.append(name).append(": no Java method ").append(camel(name)).append('\n');
            }
        }
        if (found < 30) {
            throw new AssertionError("the header scan found only " + found + " functions");
        }
        if (missing.length() > 0) {
            throw new AssertionError(missing.toString());
        }
        System.out.println("CoverageTest ok: " + found + " functions");
    }
}

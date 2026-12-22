package com.ricemath.knots;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

/** The user page holds the example source, its real output, an error example and each function. */
public final class DocsTest {
    private DocsTest() {
    }

    private static void need(String page, String text, String what) {
        if (!page.contains(text)) {
            throw new AssertionError("java/README.md lacks " + what);
        }
    }

    /**
     * Run the test.
     *
     * @param args the file with the real output of the example
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        String page = Files.readString(Path.of("java/README.md"));
        need(page, Files.readString(Path.of("java/examples/Example.java")).strip(), "the example source");
        need(page, Files.readString(Path.of(args[0])).strip(), "the output of the example");
        need(page, "## How to read an error", "the error section");
        need(page, "error INVALID_INPUT in crossings", "an error example");
        for (var m : Knots.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(m.getModifiers())) {
                String snake = m.getName().replaceAll("([A-Z])", "_$1").toLowerCase();
                String lower = m.getName().equals("version") ? "version" : snake;
                need(page, "\n### " + lower + "\n", "a section for " + m.getName());
            }
        }
        System.out.println("DocsTest ok");
    }
}

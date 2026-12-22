package com.ricemath.knots;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;

/** Find and load the C library once. */
@SuppressWarnings("restricted")
final class Loader {
    static final String PROPERTY = "ricemath.knots.lib";
    static final String VARIABLE = "RICEMATH_KNOTS_LIB";
    static final String NAME = "ricemath_knots_capi";

    private Loader() {
    }

    static SymbolLookup load() {
        String file = System.mapLibraryName(NAME);
        StringBuilder tried = new StringBuilder();
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(VARIABLE);
        }
        if (path != null && !path.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            } catch (RuntimeException e) {
                tried.append(" The named file ").append(path).append(" did not load.");
            }
        }
        String resource = "/com/ricemath/knots/native/" + file;
        try (InputStream in = Loader.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path copy = Files.createTempFile("ricemath-knots-", "-" + file);
                copy.toFile().deleteOnExit();
                Files.copy(in, copy, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(copy, Arena.global());
            }
        } catch (IOException | RuntimeException e) {
            tried.append(" The library in the jar did not load.");
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (RuntimeException e) {
            throw new UnsatisfiedLinkError("Cannot load the knots library. Set the system property "
                + PROPERTY + " or the environment variable " + VARIABLE + " to the file " + file
                + "." + tried);
        }
    }
}

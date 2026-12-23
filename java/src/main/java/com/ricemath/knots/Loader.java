package com.ricemath.knots;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;

/** Find and load the C library once. */
@SuppressWarnings("restricted")
final class Loader {
    static final String PROPERTY = "ricemath.knots.lib";
    static final String VARIABLE = "RICEMATH_KNOTS_LIB";
    static final String NAME = "ricemath_knots_capi";

    private Loader() {
    }

    /**
     * The platform name of the jar folder, for example linux-x86_64.
     *
     * @param osName the value of os.name
     * @param archName the value of os.arch
     * @return the folder name, with the words unknown-os or unknown-arch for a platform with no name here
     */
    static String platform(String osName, String archName) {
        String os = osName.toLowerCase(Locale.ROOT);
        String arch = archName.toLowerCase(Locale.ROOT);
        String o = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos"
            : os.contains("linux") ? "linux" : "unknown-os-" + os.replace(' ', '_');
        String a = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : "unknown-arch-" + arch.replace(' ', '_');
        return o + "-" + a;
    }

    /**
     * Copy the library of one platform from the jar to a private temporary folder.
     *
     * @param platform the platform folder name
     * @param file the library file name
     * @return the copied file, or null when the jar holds no library for the platform
     * @throws IOException when the copy fails
     */
    static Path extract(String platform, String file) throws IOException {
        try (InputStream in = Loader.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-knots-");
            Path copy = dir.resolve(file);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                copy.toFile().delete();
                dir.toFile().delete();
            }));
            Files.copy(in, copy, StandardCopyOption.REPLACE_EXISTING);
            return copy;
        }
    }

    /**
     * The error for a platform that the jar does not hold.
     *
     * @param platform the platform folder name
     * @param file the library file name
     * @return the error, which names the platform and the property
     */
    static UnsatisfiedLinkError missing(String platform, String file) {
        return new UnsatisfiedLinkError("Cannot load the knots library for the platform " + platform
            + ": the jar holds no native/" + platform + "/" + file + ". Set the system property "
            + PROPERTY + " or the environment variable " + VARIABLE + " to the file " + file + ".");
    }

    static SymbolLookup load() {
        String file = System.mapLibraryName(NAME);
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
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
        try {
            Path copy = extract(platform, file);
            if (copy != null) {
                return SymbolLookup.libraryLookup(copy, Arena.global());
            }
        } catch (IOException | RuntimeException e) {
            tried.append(" The library in the jar did not load.");
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (RuntimeException e) {
            throw new UnsatisfiedLinkError(missing(platform, file).getMessage() + tried);
        }
    }
}

package com.ricemath.knots;

/** The loader names the platform and the property when the jar holds no library. */
public final class LoaderTest {
    private LoaderTest() {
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
     * @throws Exception when the loader fails
     */
    public static void main(String[] args) throws Exception {
        check(Loader.platform("Linux", "amd64").equals("linux-x86_64"), "linux");
        check(Loader.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos");
        check(Loader.platform("Windows 11", "AMD64").equals("windows-x86_64"), "windows");
        String odd = Loader.platform("Plan9", "riscv");
        check(odd.contains("unknown-os-plan9") && odd.contains("unknown-arch-riscv"), odd);

        check(Loader.extract("plan9-riscv", "libx.so") == null, "no library expected");
        UnsatisfiedLinkError e = Loader.missing("plan9-riscv", "libx.so");
        check(e.getMessage().contains("plan9-riscv"), "platform not named: " + e.getMessage());
        check(e.getMessage().contains(Loader.PROPERTY), "property not named: " + e.getMessage());
        System.out.println(e.getMessage());
    }
}

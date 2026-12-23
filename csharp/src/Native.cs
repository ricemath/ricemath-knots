using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Knots;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RmLaurent
{
    public int Low;
    public uint Len;
    public fixed long Coeffs[128];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RmPoly2
{
    public fixed long Coeffs[64 * 32];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RmDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RmPd
{
    public uint Count;
    public fixed byte Crossings[64 * 4];
    public fixed sbyte Signs[64];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RmBraid
{
    public uint Strands;
    public uint Len;
    public fixed sbyte Letters[64];
}

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_knots_capi";
    internal const string Variable = "RICEMATH_KNOTS_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_knots_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_knots_capi.dylib"
        : "libricemath_knots_capi.so";

    // The folder name of the package: linux-x64, osx-arm64, win-x64 and so on.
    internal static string PortableRid =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
        + "-" + RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr handle))
            {
                return handle;
            }

            throw Missing($"the file {file} named by {Variable} cannot be loaded");
        }

        string[] folders =
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", PortableRid, "native"),
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native"),
            AppContext.BaseDirectory,
        };
        foreach (string folder in folders)
        {
            string candidate = Path.Combine(folder, FileName);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr packed))
            {
                return packed;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw Missing("no library was found");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"RiceMath.Knots: {why}. Set the environment variable {Variable} to the full path of the file {FileName}.");

    [LibraryImport(Lib, EntryPoint = "rm_knots_error_kind")]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Lib, EntryPoint = "rm_knots_version")]
    internal static partial byte* Version();

    [LibraryImport(Lib, EntryPoint = "rm_knots_alexander_polynomial")]
    internal static partial int Alexander(RmPd* pd, RmLaurent* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_conway_polynomial")]
    internal static partial int Conway(RmPd* pd, RmLaurent* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_kauffman_bracket")]
    internal static partial int KauffmanBracket(RmPd* pd, RmLaurent* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_jones_polynomial")]
    internal static partial int Jones(RmPd* pd, RmLaurent* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_homfly_polynomial")]
    internal static partial int Homfly(RmPd* pd, RmPoly2* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_knot_determinant")]
    internal static partial int Determinant(RmPd* pd, ulong* o, RmDetail* d);

    // The next group has the same shape: a diagram in, one 32-bit value out.
    [LibraryImport(Lib, EntryPoint = "rm_knots_is_tricolorable")]
    internal static partial int IsTricolorable(RmPd* pd, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_writhe")]
    internal static partial int Writhe(RmPd* pd, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_is_alternating")]
    internal static partial int IsAlternating(RmPd* pd, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_arf_invariant")]
    internal static partial int Arf(RmPd* pd, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_is_plus_adequate")]
    internal static partial int IsPlusAdequate(RmPd* pd, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_is_minus_adequate")]
    internal static partial int IsMinusAdequate(RmPd* pd, int* o, RmDetail* d);

    // A diagram in, one size value out.
    [LibraryImport(Lib, EntryPoint = "rm_knots_component_count")]
    internal static partial int ComponentCount(RmPd* pd, nuint* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_seifert_circle_count")]
    internal static partial int SeifertCircleCount(RmPd* pd, nuint* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_all_a_state_circles")]
    internal static partial int AllACircles(RmPd* pd, nuint* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_all_b_state_circles")]
    internal static partial int AllBCircles(RmPd* pd, nuint* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_braid_index_lower_bound")]
    internal static partial int BraidIndexLowerBound(RmPd* pd, nuint* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_kink_count")]
    internal static partial int KinkCount(RmPd* pd, nuint* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_linking_number")]
    internal static partial int LinkingNumber(RmPd* pd, nuint i, nuint j, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_mirror")]
    internal static partial int Mirror(RmPd* pd, RmPd* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_remove_kinks")]
    internal static partial int RemoveKinks(RmPd* pd, RmPd* o, nuint* circles, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_fox_coloring_count")]
    internal static partial int FoxColoringCount(RmPd* pd, uint p, ulong* lo, ulong* hi, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_fox_coloring_count_mod")]
    internal static partial int FoxColoringCountMod(RmPd* pd, uint n, ulong* lo, ulong* hi, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_is_fox_colorable")]
    internal static partial int IsFoxColorable(RmPd* pd, uint n, int* o, RmDetail* d);

    // Braid functions.
    [LibraryImport(Lib, EntryPoint = "rm_knots_braid_closure")]
    internal static partial int BraidClosure(RmBraid* b, RmPd* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_exponent_sum")]
    internal static partial int ExponentSum(RmBraid* b, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_handle_reduce")]
    internal static partial int HandleReduce(RmBraid* b, RmBraid* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_is_trivial_braid")]
    internal static partial int IsTrivialBraid(RmBraid* b, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_braids_equal")]
    internal static partial int BraidsEqual(RmBraid* a, RmBraid* b, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_sigma_compare")]
    internal static partial int SigmaCompare(RmBraid* a, RmBraid* b, int* o, RmDetail* d);

    [LibraryImport(Lib, EntryPoint = "rm_knots_burau_matrix")]
    internal static partial int Burau(RmBraid* b, ulong* work, nuint capacity, RmLaurent* o, nuint* written, RmDetail* d);
}

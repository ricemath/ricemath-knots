using System.Globalization;
using System.Text;
using System.Text.RegularExpressions;
using RiceMath.Knots;

// A console program: each test throws on a failure, and the exit code is then not zero.
// Usage: Tests <repository root>
string root = args.Length > 0 ? args[0] : ".";
var tests = new (string Name, Action Run)[]
{
    ("loader", () => Tests.Loader()),
    ("coverage", () => Tests.Coverage(root)),
    ("errors", Tests.Errors),
    ("replay", () => Tests.Replay(root)),
    ("burau", Tests.Burau),
    ("threads", () => Tests.Threads(root)),
};
int failed = 0;
foreach ((string name, Action run) in tests)
{
    try
    {
        run();
        Console.WriteLine($"{name} ok");
    }
    catch (Exception e)
    {
        failed++;
        Console.Error.WriteLine($"{name} FAILED: {e.Message}");
    }
}

return failed == 0 ? 0 : 1;

internal static class Tests
{
    private static readonly PdCode Trefoil = PdCode.Of(new[]
    {
        new[] { 1, 5, 2, 4 }, new[] { 3, 1, 4, 6 }, new[] { 5, 3, 6, 2 },
    });

    private static void Check(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException(what);
        }
    }

    public static void Loader()
    {
        const string name = "RICEMATH_KNOTS_LIB";
        string? good = Environment.GetEnvironmentVariable(name);
        Environment.SetEnvironmentVariable(name, "/nonexistent/ricemath_knots_capi_missing");
        try
        {
            Knots.Version();
            Check(false, "a missing library gave no error");
        }
        catch (DllNotFoundException e)
        {
            Check(e.Message.Contains(name) && e.Message.Contains("ricemath_knots_capi"), e.Message);
        }
        finally
        {
            Environment.SetEnvironmentVariable(name, good);
        }

        Check(Knots.Version().Length > 0, "version after the loader error");
    }

    public static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_knots.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var exceptions = new HashSet<string> { "error_kind", "error_kind_name" };
        var methods = typeof(Knots).GetMethods().Select(m => m.Name).ToHashSet();
        var missing = new StringBuilder();
        int found = 0;
        foreach (Match m in Regex.Matches(header, @"\brm_knots_([a-z0-9_]+)\("))
        {
            string name = m.Groups[1].Value;
            found++;
            string pascal = string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
            if (exceptions.Contains(name))
            {
                if (!page.Contains($"`{name}`"))
                {
                    missing.Append($"{name}: the reason is not in csharp/README.md\n");
                }
            }
            else if (!methods.Contains(pascal))
            {
                missing.Append($"{name}: no C# method {pascal}\n");
            }
        }

        Check(found >= 30, $"the header scan found only {found} functions");
        Check(missing.Length == 0, missing.ToString());
    }

    public static void Errors()
    {
        var e = Assert<KnotsException>(() => Knots.Writhe(PdCode.Of(new[] { new[] { 1, 2, 3, 9 } })));
        Check(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
        Check(e.Field.Length > 0 && e.Reason.Length > 0, "field and reason");
        Check(e.Argument == 0, "argument " + e.Argument);
        e = Assert<KnotsException>(() => Knots.LinkingNumber(Trefoil, 0, 7));
        Check(e.Kind == ErrorKind.InvalidInput && e.Field == "j", e.Message);
        e = Assert<KnotsException>(() => Knots.ExponentSum(new Braid(99, new[] { 1 })));
        Check(e.Kind == ErrorKind.InvalidInput, e.Message);
        e = Assert<KnotsException>(() => Knots.IsFoxColorable(Trefoil, 0));
        Check(e.Kind == ErrorKind.InvalidInput, e.Message);
        Check(Knots.Writhe(Trefoil) != 0, "the process works after errors");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    public static void Burau()
    {
        Laurent[] m = Knots.BurauMatrix(new Braid(3, new[] { 1, 2, -1 }));
        Check(m.Length == 9, "burau entries " + m.Length);
    }

    private static PdCode Pd(string text) =>
        text == "-"
            ? PdCode.Of(Array.Empty<int[]>())
            : PdCode.Of(text.Split(';').Select(c => c.Split(',').Select(int.Parse).ToArray()).ToArray());

    private static Braid ParseBraid(string text)
    {
        string[] parts = text.Split(':');
        int[] letters = parts.Length > 1 && parts[1].Length > 0 ? parts[1].Split(',').Select(int.Parse).ToArray() : Array.Empty<int>();
        return Braid.Of(int.Parse(parts[0], CultureInfo.InvariantCulture), letters);
    }

    private static string Lau(Laurent p) =>
        p.Coeffs.Length == 0 ? string.Empty : p.Low + string.Concat(p.Coeffs.Select(c => ";" + c));

    private static string PdText(PdCode p)
    {
        var sb = new StringBuilder().Append(p.Crossings.Length);
        for (int i = 0; i < p.Crossings.Length; i++)
        {
            foreach (int l in p.Crossings[i])
            {
                sb.Append(';').Append(l);
            }

            sb.Append(';').Append(p.Signs[i]);
        }

        return sb.ToString();
    }

    private static string Homfly(Poly2 p)
    {
        int vlo = 64, vhi = -1, zlo = 32, zhi = -1;
        for (int a = 0; a < 64; a++)
        {
            for (int b = 0; b < 32; b++)
            {
                if (p.Table[a, b] != 0)
                {
                    vlo = Math.Min(vlo, a);
                    vhi = Math.Max(vhi, a);
                    zlo = Math.Min(zlo, b);
                    zhi = Math.Max(zhi, b);
                }
            }
        }

        if (vhi < 0)
        {
            return "0;0;1;1;0";
        }

        var sb = new StringBuilder($"{vlo - 32};{zlo - 12};{vhi - vlo + 1};{zhi - zlo + 1}");
        for (int a = vlo; a <= vhi; a++)
        {
            for (int b = zlo; b <= zhi; b++)
            {
                sb.Append(';').Append(p.Table[a, b]);
            }
        }

        return sb.ToString();
    }

    private static string B(bool v) => v ? "1" : "0";

    private static string? Run(string fn, string[] row)
    {
        PdCode pd = Pd(row[2]);
        string braid = row[3];
        string[] ints = row[4] == "-" ? Array.Empty<string>() : row[4].Split(';');
        return fn switch
        {
            "alexander_polynomial" => Lau(Knots.AlexanderPolynomial(pd)),
            "conway_polynomial" => Lau(Knots.ConwayPolynomial(pd)),
            "kauffman_bracket" => Lau(Knots.KauffmanBracket(pd)),
            "jones_polynomial" => Lau(Knots.JonesPolynomial(pd)),
            "knot_determinant" => Knots.KnotDeterminant(pd).ToString(CultureInfo.InvariantCulture),
            "is_tricolorable" => B(Knots.IsTricolorable(pd)),
            "is_alternating" => B(Knots.IsAlternating(pd)),
            "is_plus_adequate" => B(Knots.IsPlusAdequate(pd)),
            "is_minus_adequate" => B(Knots.IsMinusAdequate(pd)),
            "component_count" => Knots.ComponentCount(pd).ToString(CultureInfo.InvariantCulture),
            "seifert_circle_count" => Knots.SeifertCircleCount(pd).ToString(CultureInfo.InvariantCulture),
            "all_a_state_circles" => Knots.AllAStateCircles(pd).ToString(CultureInfo.InvariantCulture),
            "all_b_state_circles" => Knots.AllBStateCircles(pd).ToString(CultureInfo.InvariantCulture),
            "braid_index_lower_bound" => Knots.BraidIndexLowerBound(pd).ToString(CultureInfo.InvariantCulture),
            "kink_count" => Knots.KinkCount(pd).ToString(CultureInfo.InvariantCulture),
            "writhe" => Knots.Writhe(pd).ToString(CultureInfo.InvariantCulture),
            "arf_invariant" => Knots.ArfInvariant(pd).ToString(CultureInfo.InvariantCulture),
            "linking_number" => Knots.LinkingNumber(pd, ulong.Parse(ints[0]), ulong.Parse(ints[1])).ToString(CultureInfo.InvariantCulture),
            "mirror" => PdText(Knots.Mirror(pd)),
            "homfly_polynomial" => Homfly(Knots.HomflyPolynomial(pd)),
            "fox_coloring_count" => Knots.FoxColoringCount(pd, uint.Parse(ints[0])).ToString(CultureInfo.InvariantCulture),
            "fox_coloring_count_mod" => Knots.FoxColoringCountMod(pd, uint.Parse(ints[0])).ToString(CultureInfo.InvariantCulture),
            "remove_kinks" => RemoveKinks(pd),
            "braid_closure" => PdText(Knots.BraidClosure(ParseBraid(braid))),
            "exponent_sum" => Knots.ExponentSum(ParseBraid(braid)).ToString(CultureInfo.InvariantCulture),
            "is_trivial_braid" => B(Knots.IsTrivialBraid(ParseBraid(braid))),
            "handle_reduce" => HandleReduce(ParseBraid(braid)),
            "braids_equal" => B(Knots.BraidsEqual(ParseBraid(braid.Split('|')[0]), ParseBraid(braid.Split('|')[1]))),
            "sigma_compare" => Knots.SigmaCompare(ParseBraid(braid.Split('|')[0]), ParseBraid(braid.Split('|')[1])).ToString(CultureInfo.InvariantCulture),
            _ => null,
        };
    }

    private static string RemoveKinks(PdCode pd)
    {
        RemovedKinks r = Knots.RemoveKinks(pd);
        return PdText(r.Diagram) + ";" + r.Circles;
    }

    private static string HandleReduce(Braid b)
    {
        Braid r = Knots.HandleReduce(b);
        return r.Strands + string.Concat(r.Letters.Select(x => ";" + x));
    }

    private static int ReplayFile(string file, List<string> failures, ref int errorRows)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(file))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal) || line.Trim().Length == 0)
            {
                continue;
            }

            string[] row = line.Split('\t');
            string error = row[5];
            string? got;
            try
            {
                got = Run(row[0], row);
                if (got is null)
                {
                    continue;
                }

                if (error != "-")
                {
                    failures.Add($"{row[0]} {row[1]}: expected error {error}, got {got}");
                    continue;
                }
            }
            catch (KnotsException e)
            {
                string want = e.Kind == ErrorKind.NoValue ? "NoValue" : "InvalidInput:" + e.Field;
                if (want != error)
                {
                    failures.Add($"{row[0]} {row[1]}: expected {error}, got {want}");
                }

                errorRows++;
                rows++;
                continue;
            }

            rows++;
            if (got != row[6])
            {
                failures.Add($"{row[0]} {row[1]}: expected {row[6]}, got {got}");
            }
        }

        return rows;
    }

    public static void Replay(string root)
    {
        string tests = Path.Combine(root, "tests");
        var failures = new List<string>();
        int errorRows = 0;
        int rows = ReplayFile(Path.Combine(tests, "fixtures", "exact.tsv"), failures, ref errorRows);
        foreach (string f in Directory.GetFiles(Path.Combine(tests, "data"), "*.tsv").Order(StringComparer.Ordinal))
        {
            rows += ReplayFile(f, failures, ref errorRows);
        }

        Console.WriteLine($"replay rows: {rows}, error rows: {errorRows}");
        Check(rows >= 1000 && errorRows > 0, "too few rows replayed");
        Check(failures.Count == 0, string.Join("\n", failures.Take(20)) + $"\n{failures.Count} failures");
    }

    public static void Threads(string root)
    {
        string[] lines = File.ReadLines(Path.Combine(root, "tests", "fixtures", "exact.tsv"))
            .Where(l => !l.StartsWith('#') && !l.StartsWith("function\t", StringComparison.Ordinal))
            .Where(l => l.Split('\t')[5] == "-")
            .Take(400).ToArray();
        var failures = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            foreach (string line in lines)
            {
                string[] row = line.Split('\t');
                try
                {
                    string? got = Run(row[0], row);
                    if (got != null && got != row[6])
                    {
                        lock (failures)
                        {
                            failures.Add($"{row[0]} {row[1]}: {got}");
                        }
                    }
                }
                catch (KnotsException e)
                {
                    lock (failures)
                    {
                        failures.Add($"{row[0]} {row[1]}: {e.Message}");
                    }
                }
            }
        })).ToArray();
        foreach (Thread t in threads)
        {
            t.Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        Check(failures.Count == 0, string.Join("\n", failures.Take(10)));
    }
}

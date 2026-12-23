using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Knots;

/// <summary>The knot functions of the C library, one static method for each function.</summary>
public static unsafe class Knots
{
    private const int WorkspaceWords = 33280;

    /// <summary>Return the version text of the core library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8((IntPtr)Native.Version()) ?? string.Empty;

    // ---- helpers -------------------------------------------------------------------------

    private static KnotsException Bad(int argument, string field, string reason) =>
        new(ErrorKind.InvalidInput, argument, field, reason);

    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }

    private static void Check(int status, RmDetail* d)
    {
        if (status == 0)
        {
            return;
        }

        int use = d->Code != 0 ? d->Code : status;
        int kind = use & 0xff;
        ErrorKind k = kind is >= 1 and <= 5 ? (ErrorKind)kind : ErrorKind.UnknownError;
        uint set = d->Set;
        throw new KnotsException(k, (use >> 8) - 1, Text(d->Field, 32), Text(d->Reason, 128))
        {
            Expected = (set & 1) != 0 ? d->Expected : null,
            Found = (set & 2) != 0 ? d->Found : null,
            Index = (set & 4) != 0 ? d->Index : null,
            ExpectedValue = (set & 8) != 0 ? d->ExpectedValue : null,
            FoundValue = (set & 16) != 0 ? d->FoundValue : null,
        };
    }

    private static void Pack(PdCode pd, RmPd* o)
    {
        int[][] x = pd.Crossings ?? Array.Empty<int[]>();
        if (x.Length > 64)
        {
            throw Bad(0, "crossings", "a diagram has at most 64 crossings");
        }

        o->Count = (uint)x.Length;
        for (int i = 0; i < x.Length; i++)
        {
            if (x[i] is null || x[i].Length != 4)
            {
                throw Bad(0, "crossings", "a crossing has four labels");
            }

            for (int j = 0; j < 4; j++)
            {
                int v = x[i][j];
                if (v < 0 || v > 255)
                {
                    throw Bad(0, "crossings", "a label is outside 1..=2n");
                }

                o->Crossings[(i * 4) + j] = (byte)v;
            }
        }
    }

    private static void Pack(Braid b, RmBraid* o, int argument = 0)
    {
        int[] l = b.Letters ?? Array.Empty<int>();
        if (l.Length > 64)
        {
            throw Bad(argument, "letters", "a braid has at most 64 letters");
        }

        if (b.Strands < 0 || b.Strands > 255)
        {
            throw Bad(argument, "strands", "a braid has 2 to 16 strands");
        }

        o->Strands = (uint)b.Strands;
        o->Len = (uint)l.Length;
        for (int i = 0; i < l.Length; i++)
        {
            if (l[i] < -127 || l[i] > 127)
            {
                throw Bad(argument, "letters", "a letter is outside the range of the strands");
            }

            o->Letters[i] = (sbyte)l[i];
        }
    }

    private static PdCode Unpack(RmPd* p, bool signs)
    {
        int n = (int)Math.Min(p->Count, 64u);
        var crossings = new int[n][];
        var s = new sbyte[signs ? n : 0];
        for (int i = 0; i < n; i++)
        {
            crossings[i] = new int[4];
            for (int j = 0; j < 4; j++)
            {
                crossings[i][j] = p->Crossings[(i * 4) + j];
            }

            if (signs)
            {
                s[i] = p->Signs[i];
            }
        }

        return new PdCode(crossings, s);
    }

    private static Laurent Unpack(RmLaurent* p)
    {
        int n = (int)Math.Min(p->Len, 128u);
        var c = new long[n];
        for (int i = 0; i < n; i++)
        {
            c[i] = p->Coeffs[i];
        }

        return new Laurent(p->Low, c);
    }

    private static Laurent LaurentOf(delegate*<RmPd*, RmLaurent*, RmDetail*, int> f, PdCode pd)
    {
        RmPd p = default;
        RmLaurent o = default;
        RmDetail d = default;
        Pack(pd, &p);
        Check(f(&p, &o, &d), &d);
        return Unpack(&o);
    }

    private static bool BoolOf(delegate*<RmPd*, int*, RmDetail*, int> f, PdCode pd) => IntOf(f, pd) != 0;

    private static int IntOf(delegate*<RmPd*, int*, RmDetail*, int> f, PdCode pd)
    {
        RmPd p = default;
        RmDetail d = default;
        int o = 0;
        Pack(pd, &p);
        Check(f(&p, &o, &d), &d);
        return o;
    }

    private static ulong SizeOf(delegate*<RmPd*, nuint*, RmDetail*, int> f, PdCode pd)
    {
        RmPd p = default;
        RmDetail d = default;
        nuint o = 0;
        Pack(pd, &p);
        Check(f(&p, &o, &d), &d);
        return o;
    }

    private static UInt128 FoxOf(delegate*<RmPd*, uint, ulong*, ulong*, RmDetail*, int> f, PdCode pd, uint n)
    {
        RmPd p = default;
        RmDetail d = default;
        ulong lo = 0;
        ulong hi = 0;
        Pack(pd, &p);
        Check(f(&p, n, &lo, &hi, &d), &d);
        return new UInt128(hi, lo);
    }

    private static int BraidInt(delegate*<RmBraid*, int*, RmDetail*, int> f, Braid b)
    {
        RmBraid p = default;
        RmDetail d = default;
        int o = 0;
        Pack(b, &p);
        Check(f(&p, &o, &d), &d);
        return o;
    }

    private static int BraidPair(delegate*<RmBraid*, RmBraid*, int*, RmDetail*, int> f, Braid a, Braid b)
    {
        RmBraid p = default;
        RmBraid q = default;
        RmDetail d = default;
        int o = 0;
        Pack(a, &p, 0);
        Pack(b, &q, 1);
        Check(f(&p, &q, &o, &d), &d);
        return o;
    }

    // ---- invariants of a diagram ----------------------------------------------------------

    /// <summary>The Alexander polynomial in t.</summary>
    public static Laurent AlexanderPolynomial(PdCode pd) => LaurentOf(&Native.Alexander, pd);

    /// <summary>The Conway polynomial in z.</summary>
    public static Laurent ConwayPolynomial(PdCode pd) => LaurentOf(&Native.Conway, pd);

    /// <summary>The Kauffman bracket in A.</summary>
    public static Laurent KauffmanBracket(PdCode pd) => LaurentOf(&Native.KauffmanBracket, pd);

    /// <summary>The Jones polynomial in t^(1/2).</summary>
    public static Laurent JonesPolynomial(PdCode pd) => LaurentOf(&Native.Jones, pd);

    /// <summary>The HOMFLY-PT polynomial in v and z.</summary>
    public static Poly2 HomflyPolynomial(PdCode pd)
    {
        RmPd p = default;
        RmDetail d = default;
        var o = new RmPoly2[1];
        Pack(pd, &p);
        fixed (RmPoly2* po = o)
        {
            Check(Native.Homfly(&p, po, &d), &d);
            var table = new long[64, 32];
            for (int a = 0; a < 64; a++)
            {
                for (int b = 0; b < 32; b++)
                {
                    table[a, b] = po->Coeffs[(a * 32) + b];
                }
            }

            return new Poly2(table);
        }
    }

    /// <summary>The knot determinant.</summary>
    public static ulong KnotDeterminant(PdCode pd)
    {
        RmPd p = default;
        RmDetail d = default;
        ulong o = 0;
        Pack(pd, &p);
        Check(Native.Determinant(&p, &o, &d), &d);
        return o;
    }

    /// <summary>Test for a non-constant colouring modulo 3.</summary>
    public static bool IsTricolorable(PdCode pd) => BoolOf(&Native.IsTricolorable, pd);

    /// <summary>The writhe: the sum of the crossing signs.</summary>
    public static int Writhe(PdCode pd) => IntOf(&Native.Writhe, pd);

    /// <summary>Test whether the diagram is alternating.</summary>
    public static bool IsAlternating(PdCode pd) => BoolOf(&Native.IsAlternating, pd);

    /// <summary>The Arf invariant of a knot.</summary>
    public static int ArfInvariant(PdCode pd) => IntOf(&Native.Arf, pd);

    /// <summary>Test plus-adequacy.</summary>
    public static bool IsPlusAdequate(PdCode pd) => BoolOf(&Native.IsPlusAdequate, pd);

    /// <summary>Test minus-adequacy.</summary>
    public static bool IsMinusAdequate(PdCode pd) => BoolOf(&Native.IsMinusAdequate, pd);

    /// <summary>Count the components.</summary>
    public static ulong ComponentCount(PdCode pd) => SizeOf(&Native.ComponentCount, pd);

    /// <summary>Count the Seifert circles.</summary>
    public static ulong SeifertCircleCount(PdCode pd) => SizeOf(&Native.SeifertCircleCount, pd);

    /// <summary>Count the circles of the all-A state.</summary>
    public static ulong AllAStateCircles(PdCode pd) => SizeOf(&Native.AllACircles, pd);

    /// <summary>Count the circles of the all-B state.</summary>
    public static ulong AllBStateCircles(PdCode pd) => SizeOf(&Native.AllBCircles, pd);

    /// <summary>A lower bound of the braid index.</summary>
    public static ulong BraidIndexLowerBound(PdCode pd) => SizeOf(&Native.BraidIndexLowerBound, pd);

    /// <summary>Count the Reidemeister I kinks.</summary>
    public static ulong KinkCount(PdCode pd) => SizeOf(&Native.KinkCount, pd);

    /// <summary>The linking number of components i and j.</summary>
    public static int LinkingNumber(PdCode pd, ulong i, ulong j)
    {
        RmPd p = default;
        RmDetail d = default;
        int o = 0;
        Pack(pd, &p);
        Check(Native.LinkingNumber(&p, (nuint)i, (nuint)j, &o, &d), &d);
        return o;
    }

    /// <summary>Mirror the diagram.</summary>
    public static PdCode Mirror(PdCode pd)
    {
        RmPd p = default;
        RmPd o = default;
        RmDetail d = default;
        Pack(pd, &p);
        Check(Native.Mirror(&p, &o, &d), &d);
        return Unpack(&o, true);
    }

    /// <summary>Remove the Reidemeister I kinks.</summary>
    public static RemovedKinks RemoveKinks(PdCode pd)
    {
        RmPd p = default;
        RmPd o = default;
        RmDetail d = default;
        nuint circles = 0;
        Pack(pd, &p);
        Check(Native.RemoveKinks(&p, &o, &circles, &d), &d);
        return new RemovedKinks(Unpack(&o, true), circles);
    }

    /// <summary>Count the Fox colourings modulo a prime p below 2^16.</summary>
    public static UInt128 FoxColoringCount(PdCode pd, uint p) => FoxOf(&Native.FoxColoringCount, pd, p);

    /// <summary>Count the Fox colourings modulo n.</summary>
    public static UInt128 FoxColoringCountMod(PdCode pd, uint n) => FoxOf(&Native.FoxColoringCountMod, pd, n);

    /// <summary>Test for a non-constant Fox colouring modulo n.</summary>
    public static bool IsFoxColorable(PdCode pd, uint n)
    {
        RmPd p = default;
        RmDetail d = default;
        int o = 0;
        Pack(pd, &p);
        Check(Native.IsFoxColorable(&p, n, &o, &d), &d);
        return o != 0;
    }

    // ---- braids ---------------------------------------------------------------------------

    /// <summary>Close the braid.</summary>
    public static PdCode BraidClosure(Braid b)
    {
        RmBraid p = default;
        RmPd o = default;
        RmDetail d = default;
        Pack(b, &p);
        Check(Native.BraidClosure(&p, &o, &d), &d);
        return Unpack(&o, true);
    }

    /// <summary>Sum the braid exponents.</summary>
    public static int ExponentSum(Braid b) => BraidInt(&Native.ExponentSum, b);

    /// <summary>The handle-reduced braid.</summary>
    public static Braid HandleReduce(Braid b)
    {
        RmBraid p = default;
        RmBraid o = default;
        RmDetail d = default;
        Pack(b, &p);
        Check(Native.HandleReduce(&p, &o, &d), &d);
        int n = (int)Math.Min(o.Len, 64u);
        var letters = new int[n];
        for (int i = 0; i < n; i++)
        {
            letters[i] = o.Letters[i];
        }

        return new Braid((int)o.Strands, letters);
    }

    /// <summary>Test whether the braid is the identity.</summary>
    public static bool IsTrivialBraid(Braid b) => BraidInt(&Native.IsTrivialBraid, b) != 0;

    /// <summary>Test whether two braids are equal.</summary>
    public static bool BraidsEqual(Braid a, Braid b) => BraidPair(&Native.BraidsEqual, a, b) != 0;

    /// <summary>Compare two braids in the Dehornoy order: -1, 0 or 1.</summary>
    public static int SigmaCompare(Braid a, Braid b) => BraidPair(&Native.SigmaCompare, a, b);

    /// <summary>The Burau matrix of the braid: strands times strands entries, row by row.</summary>
    public static Laurent[] BurauMatrix(Braid b)
    {
        RmBraid p = default;
        RmDetail d = default;
        Pack(b, &p);
        int count = b.Strands * b.Strands;
        var work = new ulong[WorkspaceWords];
        var o = new RmLaurent[Math.Max(count, 1)];
        nuint written = 0;
        fixed (ulong* w = work)
        fixed (RmLaurent* po = o)
        {
            Check(Native.Burau(&p, w, (nuint)count, po, &written, &d), &d);
            var result = new Laurent[(int)written];
            for (int k = 0; k < result.Length; k++)
            {
                result[k] = Unpack(po + k);
            }

            return result;
        }
    }
}

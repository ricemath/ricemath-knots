namespace RiceMath.Knots;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,
    /// <summary>There is no representable result.</summary>
    NoValue = 2,
    /// <summary>A pointer that the caller gave is null.</summary>
    NullPointer = 3,
    /// <summary>A call of the core library panicked.</summary>
    Panic = 4,
    /// <summary>An error kind that this version does not know.</summary>
    UnknownError = 5,
}

/// <summary>The error of a call: the error kind and the fields of the error detail.</summary>
public sealed class KnotsException : Exception
{
    /// <summary>Build an error from its fields.</summary>
    public KnotsException(ErrorKind kind, int argument, string field, string reason)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Field = field;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument that is wrong, or -1.</summary>
    public int Argument { get; }

    /// <summary>The name of the input that is wrong.</summary>
    public string Field { get; }

    /// <summary>The reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>The expected integer, when the library gives it.</summary>
    public ulong? Expected { get; init; }

    /// <summary>The found integer, when the library gives it.</summary>
    public ulong? Found { get; init; }

    /// <summary>The index, when the library gives it.</summary>
    public ulong? Index { get; init; }

    /// <summary>The expected real value, when the library gives it.</summary>
    public double? ExpectedValue { get; init; }

    /// <summary>The found real value, when the library gives it.</summary>
    public double? FoundValue { get; init; }
}

/// <summary>A knot diagram: four labels for each crossing, and on output one sign for each crossing.</summary>
/// <param name="Crossings">The crossings; each has four labels.</param>
/// <param name="Signs">The signs of the crossings, or empty on input.</param>
public readonly record struct PdCode(int[][] Crossings, sbyte[] Signs)
{
    /// <summary>Build a diagram from the crossings, with no signs.</summary>
    public static PdCode Of(int[][] crossings) => new(crossings, Array.Empty<sbyte>());
}

/// <summary>A braid word.</summary>
/// <param name="Strands">The number of strands.</param>
/// <param name="Letters">The letters: plus or minus a strand number from 1.</param>
public readonly record struct Braid(int Strands, int[] Letters)
{
    /// <summary>Build a braid from a slice of letters.</summary>
    public static Braid Of(int strands, ReadOnlySpan<int> letters) => new(strands, letters.ToArray());
}

/// <summary>A Laurent polynomial: Coeffs[k] is the coefficient of t^(Low+k).</summary>
/// <param name="Low">The lowest power.</param>
/// <param name="Coeffs">The coefficients from the lowest power up.</param>
public readonly record struct Laurent(int Low, long[] Coeffs);

/// <summary>A polynomial in v and z: Coefficient(a, b) is the coefficient of v^a z^b.</summary>
/// <param name="Table">The 64 by 32 table of coefficients; row a+32, column b+12.</param>
public readonly record struct Poly2(long[,] Table)
{
    /// <summary>Return the coefficient of v^a z^b.</summary>
    public long Coefficient(int a, int b) => Table[a + 32, b + 12];
}

/// <summary>The result of RemoveKinks.</summary>
/// <param name="Diagram">The diagram without the kinks.</param>
/// <param name="Circles">The count of circles that the removal left.</param>
public readonly record struct RemovedKinks(PdCode Diagram, ulong Circles);

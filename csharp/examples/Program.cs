using RiceMath.Knots;

PdCode trefoil = PdCode.Of(new[]
{
    new[] { 1, 5, 2, 4 }, new[] { 3, 1, 4, 6 }, new[] { 5, 3, 6, 2 },
});
Laurent alexander = Knots.AlexanderPolynomial(trefoil);
Console.WriteLine($"lowest power {alexander.Low}, coefficients [{string.Join(", ", alexander.Coeffs)}]");
Console.WriteLine($"determinant {Knots.KnotDeterminant(trefoil)}");
Console.WriteLine($"tricolorable {Knots.IsTricolorable(trefoil)}");
try
{
    Knots.Writhe(PdCode.Of(new[] { new[] { 1, 2, 3, 9 } }));
}
catch (KnotsException e)
{
    Console.WriteLine($"error {e.Kind} in {e.Field}: {e.Reason}");
}

Imports RiceMath.Knots

Module Program
    Sub Main()
        Dim trefoil As PdCode = PdCode.Of({New Integer() {1, 5, 2, 4}, New Integer() {3, 1, 4, 6}, New Integer() {5, 3, 6, 2}})
        Dim alexander As Laurent = Knots.AlexanderPolynomial(trefoil)
        Console.WriteLine("lowest power " & alexander.Low & ", coefficients [" & String.Join(", ", alexander.Coeffs) & "]")
        Console.WriteLine("determinant " & Knots.KnotDeterminant(trefoil))
        Console.WriteLine("tricolorable " & Knots.IsTricolorable(trefoil))
        Try
            Knots.Writhe(PdCode.Of({New Integer() {1, 2, 3, 9}}))
        Catch e As KnotsException
            Console.WriteLine("error " & e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
        End Try
    End Sub
End Module

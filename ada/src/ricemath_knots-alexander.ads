generic
package Ricemath_Knots.Alexander with SPARK_Mode => On is
   package Poly_Results is new Results (Laurent_Poly);
   package Scalar_Results is new Results (Interfaces.Unsigned_64);
   --  Dimensionless symmetric Delta(t), Delta(1)=1, from an Alexander minor.
   --  InvalidInput pd: knot first, then <=20 crossings; NoValue: normalization.
   function Alexander_Polynomial (Pd : Pd_Code) return Poly_Results.Result;
   --  Dimensionless nabla(z): Delta(t)=nabla(t^(1/2)-t^(-1/2)).
   --  Same input errors as Alexander; NoValue for coefficient overflow.
   function Conway_Polynomial (Pd : Pd_Code) return Poly_Results.Result;
   --  Dimensionless |Delta(-1)|. Same errors as Alexander and evaluation.
   function Knot_Determinant (Pd : Pd_Code) return Scalar_Results.Result;
   --  Dimensionless coefficient of z^2 in nabla modulo 2, in {0,1}.
   --  Same errors as Conway.
   function Arf_Invariant (Pd : Pd_Code) return Scalar_Results.Result;
   function Low_Exponent (P : Laurent_Poly) return Integer is (Integer (P.Low));
   function High_Exponent (P : Laurent_Poly) return Integer is
     (Integer (P.Low) + P.Length - 1);
   function Coefficient (P : Laurent_Poly; E : Integer)
     return Interfaces.Integer_64;
end Ricemath_Knots.Alexander;

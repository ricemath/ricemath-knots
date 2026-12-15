generic
package Ricemath_Knots.Colorings with SPARK_Mode => On is
   type Coloring_Count is mod 2**128;
   package Count_Results is new Results (Coloring_Count);
   package Boolean_Results is new Results (Boolean);
   --  Dimensionless p^(arcs-rank) over GF(p), including constant colors.
   --  InvalidInput p: not prime below 2^16. NoValue: count exceeds u128.
   function Fox_Coloring_Count
     (Pd : Pd_Code; P : Interfaces.Unsigned_32) return Count_Results.Result;
   --  Dimensionless: nullity over GF(3) >= 2. No errors or count overflow.
   function Is_Tricolorable (Pd : Pd_Code) return Boolean;
   --  Dimensionless product of prime-power kernels modulo n.
   --  InvalidInput n: outside 2 <= n < 2^16. NoValue: count exceeds u128.
   function Fox_Coloring_Count_Mod
     (Pd : Pd_Code; N : Interfaces.Unsigned_32) return Count_Results.Result;
   --  Dimensionless: a prime-power kernel exceeds its constant colors.
   --  InvalidInput n: outside 2 <= n < 2^16. No count overflow.
   function Is_Fox_Colorable
     (Pd : Pd_Code; N : Interfaces.Unsigned_32) return Boolean_Results.Result;
end Ricemath_Knots.Colorings;

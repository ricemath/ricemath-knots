generic
package Ricemath_Knots.Bracket with SPARK_Mode => On is
   package Poly_Results is new Results (Laurent_Poly);
   --  Dimensionless Kauffman bracket in A, normalized to <unknot> = 1.
   --  InvalidInput pd when the diagram has more than Max_Bracket_Crossings
   --  crossings. NoValue when the state sum or the polynomial exceeds its
   --  storage. The Rust two-strand shortcut is not used: the state sum gives
   --  the same value.
   function Kauffman_Bracket (Pd : Pd_Code) return Poly_Results.Result;
   --  Dimensionless Jones polynomial in t. Same errors as Kauffman_Bracket.
   function Jones_Polynomial (Pd : Pd_Code) return Poly_Results.Result;
   --  Circle counts of the all-A and all-B states; at least 1. No errors.
   function All_A_State_Circles (Pd : Pd_Code) return Positive;
   function All_B_State_Circles (Pd : Pd_Code) return Positive;
   --  True when no crossing joins a circle of the extreme state to itself.
   --  No errors; a diagram with no crossing is adequate.
   function Is_Plus_Adequate (Pd : Pd_Code) return Boolean;
   function Is_Minus_Adequate (Pd : Pd_Code) return Boolean;
end Ricemath_Knots.Bracket;

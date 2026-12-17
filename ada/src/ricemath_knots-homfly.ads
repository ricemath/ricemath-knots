generic
package Ricemath_Knots.Homfly with SPARK_Mode => On is
   package Poly_Results is new Results (Poly2);
   package Bound_Results is new Results (Natural);
   --  Unitless P: v^-1 P(L+) - v P(L-) = z P(L0), P(unknot)=1.
   --  InvalidInput pd above 20 crossings; NoValue for window or overflow.
   function Homfly_Polynomial (Pd : Pd_Code) return Poly_Results.Result;
   --  Unitless span_v(P)/2+1. Polynomial errors propagate.
   --  NoValue if P has no v range.
   function Braid_Index_Lower_Bound (Pd : Pd_Code) return Bound_Results.Result;
   --  Unitless coefficient of v^V z^Z; zero outside the window, no errors.
   function Coefficient
     (P : Poly2; V, Z : Integer) return Interfaces.Integer_64;
   type Exponent_Range is record
      Low  : Integer := 0;
      High : Integer := -1;
   end record;
   --  Unitless min/max powers of v (True) or z; empty if zero, no errors.
   function Exponents (P : Poly2; V_Axis : Boolean) return Exponent_Range;
end Ricemath_Knots.Homfly;

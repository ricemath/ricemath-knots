generic
package Ricemath_Knots.Diagram with SPARK_Mode => On is
   package Integer_Results is new Results (Integer);
   --  Dimensionless count of components; the empty code is one unknot.
   --  No errors.
   function Component_Count (Pd : Pd_Code) return Positive;
   --  Dimensionless writhe: the sum of the crossing signs. No errors.
   function Writhe (Pd : Pd_Code) return Integer;
   --  Dimensionless linking number: half the sum of the signs of the
   --  crossings between components I and J (zero-based).
   --  InvalidInput i: not below the component count.
   --  InvalidInput j: not below the component count, or equal to i.
   function Linking_Number
     (Pd : Pd_Code; I, J : Natural) return Integer_Results.Result;
   --  Component of an edge label in 1 .. 2n, zero-based; 0 outside the range.
   function Component_Of (Pd : Pd_Code; Edge : Edge_Label) return Natural;
end Ricemath_Knots.Diagram;

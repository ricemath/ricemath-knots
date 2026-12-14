with Ricemath_Knots;

package Ricemath_Knots_Proof with SPARK_Mode => On is
   --  Non-generic unit: gives GNATprove a body to analyze.
   package Long_Instance is new Ricemath_Knots (Long_Float);

   function Clamp_Crossings (N : Integer) return Natural
      with Post => Clamp_Crossings'Result <= Long_Instance.Max_Crossings;
end Ricemath_Knots_Proof;

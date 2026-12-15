package body Ricemath_Knots_Proof
  with SPARK_Mode => On
is
   function Clamp_Crossings (N : Integer) return Natural is
   begin
      return Integer'Max (0, Integer'Min (N, Long_Instance.Max_Crossings));
   end Clamp_Crossings;
end Ricemath_Knots_Proof;

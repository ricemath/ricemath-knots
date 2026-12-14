package body Ricemath_Knots_Proof
  with SPARK_Mode => On
is
   function Clamp_Crossings (N : Integer) return Natural is
   begin
      if N < 0 then
         return 0;
      elsif N > Long_Instance.Max_Crossings then
         return Long_Instance.Max_Crossings;
      else
         return N;
      end if;
   end Clamp_Crossings;
end Ricemath_Knots_Proof;

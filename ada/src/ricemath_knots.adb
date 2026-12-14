package body Ricemath_Knots
  with SPARK_Mode => On
is
   function Display (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Invalid_Input =>
            return "invalid input " & Fault.Name & ": " & Fault.Reason;

         when No_Value      =>
            return "no value: " & Fault.Reason;
      end case;
   end Display;
end Ricemath_Knots;

with Interfaces;

package body Ricemath_Knots.Diagram
  with SPARK_Mode => On
is
   use Interfaces;
   function Positive_At (Pd : Pd_Code; X : Natural) return Boolean
   is ((Pd.Positive and Shift_Left (Unsigned_64'(1), X)) /= 0)
   with Pre => X < Max_Crossings;
   function Component_Of (Pd : Pd_Code; Edge : Edge_Label) return Natural is
      N : Natural := 0;
   begin
      if Edge = 0 or else Natural (Edge) > 2 * Pd.Count then
         return 0;
      end if;
      for E in 0 .. Natural (Edge) - 1 loop
         N := N + Boolean'Pos (Pd.Starts (E));
      end loop;
      return N;
   end Component_Of;
   function Component_Count (Pd : Pd_Code) return Positive is
      N : Natural := 0;
   begin
      for S of Pd.Starts loop
         N := N + Boolean'Pos (S);
      end loop;
      return Positive'Max (1, N);
   end Component_Count;
   function Writhe (Pd : Pd_Code) return Integer is
      Sum : Integer := 0;
   begin
      for X in 0 .. Pd.Count - 1 loop
         Sum := Sum + (if Positive_At (Pd, X) then 1 else -1);
      end loop;
      return Sum;
   end Writhe;
   function Linking_Number
     (Pd : Pd_Code; I, J : Natural) return Integer_Results.Result
   is
      C   : constant Natural := Component_Count (Pd);
      Sum : Integer := 0;
   begin
      if I >= C then
         return
           Integer_Results.Invalid ("i", "must be below the component count");
      elsif J >= C or else J = I then
         return
           Integer_Results.Invalid
             ("j", "must be below the component count and differ from i");
      end if;
      for X in 0 .. Pd.Count - 1 loop
         declare
            Pos : constant Boolean := Positive_At (Pd, X);
            U   : constant Natural :=
              Component_Of (Pd, Pd.Crossings (X) (0)) - 1;
            O   : constant Natural :=
              Component_Of (Pd, Pd.Crossings (X) (if Pos then 3 else 1)) - 1;
         begin
            if (U = I and then O = J) or else (U = J and then O = I) then
               Sum := Sum + (if Pos then 1 else -1);
            end if;
         end;
      end loop;
      return (True, No_Value, 0, 0, Sum / 2);
   end Linking_Number;
end Ricemath_Knots.Diagram;

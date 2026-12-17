with Ricemath_Knots;
with Ricemath_Knots.Alexander;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Diagram;

package body Knots_Example is
   package K is new Ricemath_Knots (Long_Float);
   package B is new K.Braids;
   package A is new K.Alexander;
   package D is new K.Diagram;

   procedure Put
     (Output : in out Ada.Strings.Unbounded.Unbounded_String; Line : String);

   procedure Put
     (Output : in out Ada.Strings.Unbounded.Unbounded_String; Line : String) is
   begin
      Ada.Strings.Unbounded.Append (Output, Line & ASCII.LF);
   end Put;

   procedure Run (Output : in out Ada.Strings.Unbounded.Unbounded_String) is
      Word    : constant B.Word_Results.Result := B.New_Braid (2, [1, 1, 1]);
      Closure : constant B.Pd_Results.Result := B.Braid_Closure (Word.Value);
      Pd      : constant K.Pd_Code := Closure.Value;
      Delta_T : constant A.Poly_Results.Result := A.Alexander_Polynomial (Pd);
      Det     : constant A.Scalar_Results.Result := A.Knot_Determinant (Pd);
      Link    : constant D.Integer_Results.Result :=
        D.Linking_Number (Pd, 0, 0);
   begin
      Put (Output, "components:" & D.Component_Count (Pd)'Image);
      Put (Output, "writhe:" & D.Writhe (Pd)'Image);
      Put (Output, "determinant:" & Det.Value'Image);
      for E in
        A.Low_Exponent (Delta_T.Value) .. A.High_Exponent (Delta_T.Value)
      loop
         Put
           (Output,
            "alexander t^"
            & E'Image
            & ":"
            & A.Coefficient (Delta_T.Value, E)'Image);
      end loop;
      if not Link.Has_Value then
         Put (Output, K.Display (Link.Fault));
      end if;
   end Run;
end Knots_Example;

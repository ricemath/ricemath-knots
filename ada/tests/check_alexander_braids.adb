with Interfaces;
with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Alexander;

procedure Check_Alexander_Braids
  (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class)
is
   pragma Unreferenced (Test);
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package A is new K.Alexander;
   subtype Int is Long_Long_Integer;
   use K;
   use B;
   use A;
   T     : Table := Read_File ("tests/fixtures/exact.tsv");
   function Image (V : Int) return String
   is (Trim (Int'Image (V), Both));
   function Numbers (S : String) return Integer_Array;
   function Numbers (S : String) return Integer_Array is
      V     : Integer_Array (0 .. S'Length) := [others => 0];
      N     : Natural := 0;
      First : Integer := S'First;
   begin
      if S = "" or S = "-" then
         return V (1 .. 0);
      end if;
      for I in S'Range loop
         if S (I) = ',' or S (I) = ';' or S (I) = ':' then
            if First > S'Last then
               return V (0 .. N - 1);
            end if;
            V (N) := Integer'Value (S (First .. I - 1));
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      if First > S'Last then
         return V (0 .. N - 1);
      end if;
      V (N) := Integer'Value (S (First .. S'Last));
      return V (0 .. N);
   end Numbers;
   function Failed (E : K.Error) return Replay_Value
   is (To_Unbounded_String ("-"),
       To_Unbounded_String
         (if E.Kind = No_Value then "NoValue" else "InvalidInput:" & E.Name));
   function Poly_For (Name : String; Pd : Pd_Code) return Poly_Results.Result;
   function Poly_For (Name : String; Pd : Pd_Code) return Poly_Results.Result
   is
   begin
      if Name = "alexander_polynomial" then
         return Alexander_Polynomial (Pd);
      end if;
      return Conway_Polynomial (Pd);
   end Poly_For;
   function Scalar_For
     (Name : String; Pd : Pd_Code) return Scalar_Results.Result;
   function Scalar_For
     (Name : String; Pd : Pd_Code) return Scalar_Results.Result is
   begin
      if Name = "knot_determinant" then
         return Knot_Determinant (Pd);
      end if;
      return Arf_Invariant (Pd);
   end Scalar_For;
   function Evaluate_Row (F : Row) return Replay_Value;
   function Evaluate_Row (F : Row) return Replay_Value is
      Name     : constant String := F (Column (T, "function"));
      Out_Text : Unbounded_String;
   begin
      if Name = "braid_closure" or Name = "exponent_sum" then
         declare
            V : constant Integer_Array := Numbers (F (Column (T, "braid")));
            W : constant Word_Results.Result :=
              New_Braid (V (0), V (1 .. V'Last));
         begin
            if not W.Has_Value then
               return Failed (W.Fault);
            end if;
            if Name = "exponent_sum" then
               Out_Text :=
                 To_Unbounded_String (Image (Int (Exponent_Sum (W.Value))));
            else
               declare
                  D : constant Pd_Results.Result := Braid_Closure (W.Value);
               begin
                  if not D.Has_Value then
                     return Failed (D.Fault);
                  end if;
                  Out_Text :=
                    To_Unbounded_String
                      (Image (Int (Crossing_Count (D.Value))));
                  for X in 0 .. Crossing_Count (D.Value) - 1 loop
                     for V of Tuple (D.Value, X) loop
                        Append (Out_Text, ";" & Image (Int (V)));
                     end loop;
                     Append
                       (Out_Text,
                        ";"
                        & (if Get_Roles (D.Value, X).Positive
                           then "1"
                           else "-1"));
                  end loop;
               end;
            end if;
         end;
      else
         declare
            D : constant Pd_Results.Result :=
              New_Pd (Numbers (F (Column (T, "pd"))));
         begin
            if not D.Has_Value then
               return Failed (D.Fault);
            end if;
            if Name = "knot_determinant" or Name = "arf_invariant" then
               declare
                  R : constant Scalar_Results.Result :=
                    Scalar_For (Name, D.Value);
               begin
                  if not R.Has_Value then
                     return Failed (R.Fault);
                  end if;
                  Out_Text := To_Unbounded_String (Image (Int (R.Value)));
               end;
            else
               declare
                  R : constant Poly_Results.Result := Poly_For (Name, D.Value);
               begin
                  if not R.Has_Value then
                     return Failed (R.Fault);
                  end if;
                  Out_Text :=
                    To_Unbounded_String (Image (Int (Low_Exponent (R.Value))));
                  for E in Low_Exponent (R.Value) .. High_Exponent (R.Value)
                  loop
                     Append
                       (Out_Text,
                        ";" & Image (Int (Coefficient (R.Value, E))));
                  end loop;
               end;
            end if;
         end;
      end if;
      return (Out_Text, To_Unbounded_String ("-"));
   end Evaluate_Row;
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      Got : constant Replay_Value := Evaluate_Row (F);
   begin
      Assert (Matches_Exact (T, F, Got), F (1) & ":" & F (2));
      return Got;
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   Names : Row;
   procedure Torus (P, Q : Positive);
   procedure Torus (P, Q : Positive) is
      use type Interfaces.Integer_64;
      use type Interfaces.Unsigned_64;
      Shift                 : constant Natural := (P - 1) * (Q - 1) / 2;
      Letters               : constant Integer_Array :=
        [for I in 1 .. (P - 1) * Q => (I - 1) mod (P - 1) + 1];
      Pd                    : constant Pd_Results.Result :=
        Braid_Closure (New_Braid (P, Letters).Value);
      Md                    : constant Pd_Results.Result :=
        Braid_Closure (New_Braid (P, [for L of Letters => -L]).Value);
      D                     : constant Poly_Results.Result :=
        Alexander_Polynomial (Pd.Value);
      N                     : constant Poly_Results.Result :=
        Conway_Polynomial (Pd.Value);
      M                     : constant Poly_Results.Result :=
        Alexander_Polynomial (Md.Value);
      Sum, Back, Minus, One : Int := 0;
      function Pow (E : Natural) return Int
      is (4**E);
   begin
      --  Given torus closures, when evaluated, then the closed form agrees.
      Assert (D.Has_Value and N.Has_Value and M.Has_Value, "torus results");
      for E in Low_Exponent (D.Value) .. High_Exponent (D.Value) loop
         Assert
           (Coefficient (D.Value, E) = Coefficient (D.Value, -E), "symmetry");
         Assert
           (Coefficient (D.Value, E) = Coefficient (M.Value, E), "mirror");
         Sum :=
           Sum + Int (Coefficient (D.Value, E)) * Pow (Natural (E + Shift));
         One := One + Int (Coefficient (D.Value, E));
         Minus :=
           Minus
           + Int (Coefficient (D.Value, E)) * (if E mod 2 = 0 then 1 else -1);
      end loop;
      Assert
        (Sum * (Pow (P) - 1) * (Pow (Q) - 1) = (Pow (P * Q) - 1) * 3
         and One = 1,
         "torus identity");
      --  Given nabla, when z=3/2, then Delta(4) is recovered.
      for E in 0 .. High_Exponent (N.Value) loop
         if E mod 2 = 1 then
            Assert (Coefficient (N.Value, E) = 0, "even Conway");
         end if;
         Back :=
           Back + Int (Coefficient (N.Value, E)) * 3**E * 2**(2 * Shift - E);
      end loop;
      Assert (Back = Sum, "Conway substitution");
      Assert
        (Knot_Determinant (Pd.Value).Value
         = Interfaces.Unsigned_64 (abs Minus),
         "determinant");
   end Torus;
begin
   --  Given all six functions, when replayed, then O, X and errors agree.
   Names.Append ("braid_closure");
   Names.Append ("exponent_sum");
   Names.Append ("alexander_polynomial");
   Names.Append ("conway_polynomial");
   Names.Append ("knot_determinant");

   for Name of Names loop
      declare
         R : constant Replay_Report := Replay (T, Name);
      begin
         Assert (R.Rows > 0 and R.Failures = 0, Name & " exact replay");
      end;
   end loop;
   T := Read_File ("tests/data/arf.tsv");
   Assert (Replay (T, "arf_invariant").Failures = 0, "Arf replay");
   Torus (2, 3);
   Torus (2, 5);
   Torus (2, 9);
   Torus (3, 4);
   Torus (3, 5);
end Check_Alexander_Braids;

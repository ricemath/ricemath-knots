--  Exact fixture replay and independent identities for both instances.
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
   use type Interfaces.Unsigned_8;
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
   function Value (S : String) return Replay_Value
   is (To_Unbounded_String (S), To_Unbounded_String ("-"));
   function Packed (D : Pd_Results.Result) return Replay_Value;
   function Packed (D : Pd_Results.Result) return Replay_Value is
      Text : Unbounded_String;
   begin
      if not D.Has_Value then
         return Failed (D.Fault);
      end if;
      Text := To_Unbounded_String (Image (Int (Crossing_Count (D.Value))));
      for X in 0 .. Crossing_Count (D.Value) - 1 loop
         for V of Tuple (D.Value, X) loop
            Append (Text, ";" & Image (Int (V)));
         end loop;
         Append
           (Text,
            ";" & Image (if Get_Roles (D.Value, X).Positive then 1 else -1));
      end loop;
      return Value (To_String (Text));
   end Packed;
   function Packed (P : Poly_Results.Result) return Replay_Value;
   function Packed (P : Poly_Results.Result) return Replay_Value is
      Text : Unbounded_String;
   begin
      if not P.Has_Value then
         return Failed (P.Fault);
      end if;
      Text := To_Unbounded_String (Image (Int (Low_Exponent (P.Value))));
      for E in Low_Exponent (P.Value) .. High_Exponent (P.Value) loop
         Append (Text, ";" & Image (Int (Coefficient (P.Value, E))));
      end loop;
      return Value (To_String (Text));
   end Packed;
   function Packed (V : Scalar_Results.Result) return Replay_Value
   is (if V.Has_Value
       then Value (Image (Int (V.Value)))
       else Failed (V.Fault));
   function Writhe (D : Pd_Code) return Integer;
   function Writhe (D : Pd_Code) return Integer is
      Sum : Integer := 0;
   begin
      for X in 0 .. Crossing_Count (D) - 1 loop
         Sum := Sum + (if Get_Roles (D, X).Positive then 1 else -1);
      end loop;
      return Sum;
   end Writhe;
   procedure Closure_Properties
     (V : Integer_Array; W : Braid_Word; D : Pd_Code);
   procedure Closure_Properties
     (V : Integer_Array; W : Braid_Word; D : Pd_Code)
   is
      Perm    : Integer_Array (1 .. V (0)) := [for I in 1 .. V (0) => I];
      Seen    : array (Perm'Range) of Boolean := [others => False];
      Cycles  : Natural := 0;
      I, Temp : Integer;
      Mirror  : constant Pd_Results.Result :=
        Braid_Closure
          (New_Braid (V (0), [for L of V (1 .. V'Last) => -L]).Value);
   begin
      --  Given a braid, when closed, then permutation and writhe agree.
      for L of V (1 .. V'Last) loop
         I := abs L;
         Temp := Perm (I);
         Perm (I) := Perm (I + 1);
         Perm (I + 1) := Temp;
      end loop;
      for Start in Perm'Range loop
         if not Seen (Start) then
            Cycles := Cycles + 1;
         end if;
         I := Start;
         while not Seen (I) loop
            Seen (I) := True;
            I := Perm (I);
         end loop;
      end loop;
      Assert
        (Component_Count (D) = Cycles and Writhe (D) = Exponent_Sum (W),
         "closure");
      Assert
        ((for all X in 0 .. Crossing_Count (D) - 1 =>
            Get_Roles (Mirror.Value, X).Under_In = Get_Roles (D, X).Over_In
            and Get_Roles (Mirror.Value, X).Under_Out
                = Get_Roles (D, X).Over_Out
            and Get_Roles (Mirror.Value, X).Over_In = Get_Roles (D, X).Under_In
            and Get_Roles (Mirror.Value, X).Over_Out
                = Get_Roles (D, X).Under_Out
            and Get_Roles (Mirror.Value, X).Positive
                /= Get_Roles (D, X).Positive),
         "mirror");
      if V'Length <= 63 then
         declare
            C : constant Pd_Results.Result :=
              Braid_Closure
                (New_Braid
                   (V (0),
                    Integer_Array'(1 => 1)
                    & V (1 .. V'Last)
                    & Integer_Array'(1 => -1))
                   .Value);
         begin
            Assert
              (Component_Count (C.Value) = Cycles
               and Writhe (C.Value) = Writhe (D),
               "conjugation");
         end;
      end if;
   end Closure_Properties;
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      Name : constant String := F (1);
   begin
      if Name = "braid_closure" or Name = "exponent_sum" then
         declare
            V : constant Integer_Array := Numbers (F (4));
            W : constant Word_Results.Result :=
              New_Braid (V (0), V (1 .. V'Last));
         begin
            if not W.Has_Value then
               return Failed (W.Fault);
            end if;
            if Name = "exponent_sum" then
               return Value (Image (Int (Exponent_Sum (W.Value))));
            end if;
            declare
               D : constant Pd_Results.Result := Braid_Closure (W.Value);
            begin
               if D.Has_Value then
                  Closure_Properties (V, W.Value, D.Value);
               end if;
               return Packed (D);
            end;
         end;
      end if;
      declare
         D : constant Pd_Results.Result := New_Pd (Numbers (F (3)));
      begin
         if not D.Has_Value then
            return Failed (D.Fault);
         end if;
         if Name = "knot_determinant" then
            return Packed (Knot_Determinant (D.Value));
         elsif Name = "arf_invariant" then
            return Packed (Arf_Invariant (D.Value));
         elsif Name = "alexander_polynomial" then
            return Packed (Alexander_Polynomial (D.Value));
         else
            return Packed (Conway_Polynomial (D.Value));
         end if;
      end;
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
        (Arf_Invariant (Pd.Value).Value = Arf_Invariant (Md.Value).Value,
         "Arf mirror");
      Assert
        (Arf_Invariant (Pd.Value).Value
         = (if Knot_Determinant (Pd.Value).Value mod 8 in 3 | 5 then 1 else 0),
         "Arf Levine");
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

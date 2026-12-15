--  Exact fixture replay for both instances.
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
   subtype DR is Pd_Results.Result;
   subtype PR is Poly_Results.Result;
   subtype WR is Word_Results.Result;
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
   function Packed (D : DR) return Replay_Value;
   function Packed (D : DR) return Replay_Value is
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
   function Packed (P : PR) return Replay_Value;
   function Packed (P : PR) return Replay_Value is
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
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      Name : constant String := F (1);
   begin
      if Name = "braid_closure" or Name = "exponent_sum" then
         declare
            V : constant Integer_Array := Numbers (F (4));
            W : constant WR := New_Braid (V (0), V (1 .. V'Last));
         begin
            if not W.Has_Value then
               return Failed (W.Fault);
            end if;
            if Name = "exponent_sum" then
               return Value (Image (Int (Exponent_Sum (W.Value))));
            end if;
            declare
               D : constant DR := Braid_Closure (W.Value);
            begin
               return Packed (D);
            end;
         end;
      end if;
      declare
         D : constant DR := New_Pd (Numbers (F (3)));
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
end Check_Alexander_Braids;

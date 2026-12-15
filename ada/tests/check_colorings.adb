with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;        use Fixture_Reader;
with Interfaces;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Colorings;
with Ricemath_Knots.Alexander;

procedure Check_Colorings
  (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class)
is
   pragma Unreferenced (Test);
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package C is new K.Colorings;
   package A is new K.Alexander;
   use K;
   use B;
   use C;
   use type Interfaces.Unsigned_32;
   subtype U32 is Interfaces.Unsigned_32;
   type Moduli is array (Positive range <>) of U32;
   type Pd_Array is array (Positive range <>) of Pd_Code;
   function Numbers (S : String) return Integer_Array;
   function Numbers (S : String) return Integer_Array is
      V     : Integer_Array (0 .. S'Length) := [others => 0];
      N     : Natural := 0;
      First : Integer := S'First;
   begin
      if S = "-" then
         return V (1 .. 0);
      end if;
      for I in S'Range loop
         if S (I) = ',' or S (I) = ';' then
            V (N) := Integer'Value (S (First .. I - 1));
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      V (N) := Integer'Value (S (First .. S'Last));
      return V (0 .. N);
   end Numbers;
   function Failed (E : K.Error) return Replay_Value
   is (To_Unbounded_String ("-"),
       To_Unbounded_String
         (if E.Kind = No_Value then "NoValue" else "InvalidInput:" & E.Name));
   function Value (V : Coloring_Count) return Replay_Value
   is (To_Unbounded_String (Trim (Coloring_Count'Image (V), Both)),
       To_Unbounded_String ("-"));
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      D : constant Pd_Results.Result := New_Pd (Numbers (F (3)));
      N : constant U32 := (if F (5) = "-" then 0 else U32'Value (F (5)));
   begin
      if not D.Has_Value then
         return Failed (D.Fault);
      elsif F (1) = "is_tricolorable" then
         return Value (Boolean'Pos (Is_Tricolorable (D.Value)));
      elsif F (1) = "is_fox_colorable" then
         declare
            R : constant Boolean_Results.Result :=
              Is_Fox_Colorable (D.Value, N);
         begin
            return
              (if R.Has_Value
               then Value (Boolean'Pos (R.Value))
               else Failed (R.Fault));
         end;
      end if;
      declare
         R          : constant Count_Results.Result :=
           (if F (1) = "fox_coloring_count"
            then Fox_Coloring_Count (D.Value, N)
            else Fox_Coloring_Count_Mod (D.Value, N));
         Det        : constant A.Scalar_Results.Result :=
           A.Knot_Determinant (D.Value);
         X, Y, Temp : Coloring_Count;
      begin
         if not R.Has_Value then
            if R.Fault.Kind = No_Value then
               Assert
                 (R.Fault.Reason
                  = "the result or an intermediate value "
                    & "does not fit the integer type",
                  "overflow error text");
               Assert
                 (Is_Fox_Colorable (D.Value, N).Value,
                  "flag avoids count overflow");
            end if;
            return Failed (R.Fault);
         end if;
         --  Given each count, when compared, then prime and flag APIs agree.
         Assert (R.Value mod Coloring_Count (N) = 0, "constant colors divide");
         Assert
           (Is_Fox_Colorable (D.Value, N).Value
            = (R.Value > Coloring_Count (N)),
            "nonconstant flag");
         Assert
           (Fox_Coloring_Count_Mod (D.Value, N).Value = R.Value,
            "prime agreement");
         if Det.Has_Value then
            X := Coloring_Count (Det.Value);
            Y := Coloring_Count (N);
            while Y /= 0 loop
               Temp := X mod Y;
               X := Y;
               Y := Temp;
            end loop;
            if X = 1 then
               Assert (R.Value = Coloring_Count (N), "coprime determinant");
            end if;
         end if;
         return Value (R.Value);
      end;
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   function Closure (Strands : Integer; Letters : Integer_Array) return Pd_Code
   is (Braid_Closure (New_Braid (Strands, Letters).Value).Value);
   function Count (D : Pd_Code; N : U32) return Coloring_Count
   is (Fox_Coloring_Count (D, N).Value);
   procedure Check_Refused (N : U32; Prime_Only : Boolean);
   procedure Check_Refused (N : U32; Prime_Only : Boolean) is
      R      : constant Count_Results.Result :=
        (if Prime_Only
         then Fox_Coloring_Count (New_Pd ([1 .. 0 => 0]).Value, N)
         else Fox_Coloring_Count_Mod (New_Pd ([1 .. 0 => 0]).Value, N));
      Name   : constant String := (if Prime_Only then "p" else "n");
      Reason : constant String :=
        (if Prime_Only
         then "must be a prime below 2^16"
         else "must satisfy 2 <= n < 2^16");
   begin
      Assert
        (not R.Has_Value
         and then R.Fault.Kind = Invalid_Input
         and then R.Fault.Name = Name
         and then R.Fault.Reason = Reason,
         "refused modulus and exact error text");
      if not Prime_Only then
         declare
            Flag : constant Boolean_Results.Result :=
              Is_Fox_Colorable (New_Pd ([1 .. 0 => 0]).Value, N);
         begin
            Assert
              (not Flag.Has_Value
               and then Display (Flag.Fault) = Display (R.Fault),
               "flag error text");
         end;
      end if;
   end Check_Refused;
   T       : Table := Read_File ("tests/fixtures/exact.tsv");
   R       : Replay_Report;
   Unknot  : constant Pd_Code := New_Pd ([1 .. 0 => 0]).Value;
   Trefoil : constant Pd_Code := Closure (2, [1, 1, 1]);
   Split   : constant Pd_Code := Closure (4, [1, 1, 1, 3, 3, 3]);
begin
   --  Both Real instances use exact integers, so no float tolerance applies.
   --  Given oracle rows, when replayed, then O, X and errors match.
   R := Replay (T, "fox_coloring_count");
   Assert
     (R.Rows = 406 and R.Error_Rows = 12 and R.Failures = 0, "count replay");
   R := Replay (T, "is_tricolorable");
   Assert (R.Rows = 71 and R.Error_Rows = 6 and R.Failures = 0, "tri replay");
   T := Read_File ("tests/data/coloring_mod.tsv");
   R := Replay (T, "fox_coloring_count_mod");
   Assert (R.Rows = 137 and R.Failures = 0, "composite replay");
   R := Replay (T, "is_fox_colorable");
   Assert (R.Rows = 137 and R.Failures = 0, "flag replay");
   --  Given refused moduli, when called, then the Rust errors are returned.
   for N of Moduli'[0, 1, 65536, 65537, U32'Last] loop
      Check_Refused (N, True);
      Check_Refused (N, False);
   end loop;
   Check_Refused (4, True);
   --  Given coprime factors, when counted, then CRT multiplies the counts.
   for D of Pd_Array'[Unknot, Trefoil, Split, Closure (3, [1, -2, 1, -2])] loop
      for M of Moduli'[3, 8, 25, 255] loop
         declare
            N : constant U32 :=
              (case M is
                 when 3      => 4,
                 when 8      => 9,
                 when 25     => 27,
                 when others => 257);
         begin
            Assert
              (Fox_Coloring_Count_Mod (D, M * N).Value
               = Fox_Coloring_Count_Mod (D, M).Value
                 * Fox_Coloring_Count_Mod (D, N).Value,
               "CRT product");
         end;
      end loop;
   end loop;
   --  Given torus knots and a split union, when counted, then route P holds.
   for P of Moduli'[2, 3, 5, 7, 11, 13] loop
      Assert (Count (Unknot, P) = Coloring_Count (P), "unknot");
      Assert (Count (Split, P) = Count (Trefoil, P)**2, "split product");
      for Size in 3 .. 7 loop
         if Size mod 2 = 1 then
            Assert
              (Count (Closure (2, [1 .. Size => 1]), P)
               = Coloring_Count (P)**(if P = U32 (Size) then 2 else 1),
               "torus");
         end if;
      end loop;
   end loop;
   Assert
     (not Is_Tricolorable (Unknot)
      and Is_Tricolorable (Trefoil)
      and Is_Tricolorable (Split),
      "tricolorable");
   Assert
     (Count (Trefoil, 5) = 5
      and Count (Closure (3, [1, -2, 1, -2]), 5) = 25
      and not Is_Tricolorable (Closure (3, [1, -2, 1, -2])),
      "figure eight");
end Check_Colorings;

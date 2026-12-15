with Interfaces;
with Ada.Integer_Text_IO;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Moves;
with Ricemath_Knots.Homfly;

package body Check_Homfly is
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package M is new K.Moves;
   package H is new K.Homfly;
   use K;
   use B;
   use H;
   subtype I64 is Interfaces.Integer_64;
   use type I64;
   function Numbers (S : String) return Integer_Array;
   function Numbers (S : String) return Integer_Array is
      V    : Integer_Array (0 .. S'Length);
      N    : Natural := 0;
      Last : Integer := S'First - 2;
   begin
      while S /= "-" and then Last + 2 <= S'Last loop
         Ada.Integer_Text_IO.Get (S (Last + 2 .. S'Last), V (N), Last);
         N := N + 1;
      end loop;
      return V (0 .. N - 1);
   end Numbers;
   function Image (V : I64) return String
   is (Trim (I64'Image (V), Both));
   function Failed (E : K.Error) return Replay_Value
   is (To_Unbounded_String ("-"),
       To_Unbounded_String
         (if E.Kind = No_Value then "NoValue" else "InvalidInput:" & E.Name));
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      D    : constant Pd_Results.Result := New_Pd (Numbers (F (3)));
      Text : Unbounded_String;
   begin
      if not D.Has_Value then
         return Failed (D.Fault);
      end if;
      if F (1) = "braid_index_lower_bound" then
         declare
            R : constant Bound_Results.Result :=
              Braid_Index_Lower_Bound (D.Value);
         begin
            if not R.Has_Value then
               return Failed (R.Fault);
            end if;
            return
              (To_Unbounded_String (Image (I64 (R.Value))),
               To_Unbounded_String ("-"));
         end;
      end if;
      declare
         R : constant Poly_Results.Result := Homfly_Polynomial (D.Value);
      begin
         if not R.Has_Value then
            return Failed (R.Fault);
         end if;
         declare
            V : constant Exponent_Range := Exponents (R.Value, True);
            Z : constant Exponent_Range := Exponents (R.Value, False);
         begin
            Text :=
              To_Unbounded_String
                (Image (I64 (V.Low))
                 & ";"
                 & Image (I64 (Z.Low))
                 & ";"
                 & Image (I64 (V.High - V.Low + 1))
                 & ";"
                 & Image (I64 (Z.High - Z.Low + 1)));
            for I in V.Low .. V.High loop
               for J in Z.Low .. Z.High loop
                  Append (Text, ";" & Image (Coefficient (R.Value, I, J)));
               end loop;
            end loop;
         end;
      end;
      return (Text, To_Unbounded_String ("-"));
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   function Closure (N : Integer; W : Integer_Array) return Pd_Code
   is (Braid_Closure (New_Braid (N, W).Value).Value);
   function Free_Coefficient
     (P : Poly2; Extra : Natural; V, Z : Integer) return I64;
   function Free_Coefficient
     (P : Poly2; Extra : Natural; V, Z : Integer) return I64
   is
      Sum    : I64 := 0;
      Choose : I64 := 1;
   begin
      for J in 0 .. Extra loop
         Sum := Sum + Choose * Coefficient (P, V + Extra - 2 * J, Z + Extra);
         if J < Extra then
            Choose := (-Choose) * I64 (Extra - J) / I64 (J + 1);
         end if;
      end loop;
      return Sum;
   end Free_Coefficient;
   procedure Identities;
   procedure Identities is
      type Diagrams is array (Positive range <>) of Pd_Code;
      Cases : constant Diagrams :=
        [Closure (2, [1, 1]),
         Closure (2, [1, 1, 1]),
         Closure (2, [-1, -1, -1]),
         Closure (3, [1, -2, 1, -2])];
   begin
      --  Given four closures, when changed, then skein and mirror agree.
      for D of Cases loop
         declare
            P : constant Poly2 := Homfly_Polynomial (D).Value;
            Q : constant Poly2 := Homfly_Polynomial (M.Mirror (D)).Value;
         begin
            for V in -31 .. 31 loop
               for Z in Poly2_Z_Min .. Poly2_Z_Max loop
                  Assert
                    (Coefficient (Q, V, Z)
                     = Coefficient (P, -V, Z)
                       * (if V mod 2 = 0 then 1 else -1),
                     "mirror variable");
               end loop;
            end loop;
            for X in 0 .. Crossing_Count (D) - 1 loop
               declare
                  Q   : constant Poly2 :=
                    Homfly_Polynomial (Switched (D, X).Value).Value;
                  S   : constant Smooth_Results.Result := Smoothed (D, X);
                  R   : constant Poly2 :=
                    Homfly_Polynomial (S.Value.Diagram).Value;
                  Pos : constant Boolean := Get_Roles (D, X).Positive;
               begin
                  for V in -30 .. 30 loop
                     for Z in -10 .. 18 loop
                        Assert
                          ((if Pos
                            then
                              Coefficient (P, V + 1, Z)
                              - Coefficient (Q, V - 1, Z)
                            else
                              Coefficient (Q, V + 1, Z)
                              - Coefficient (P, V - 1, Z))
                           = Free_Coefficient (R, S.Value.Circles, V, Z - 1),
                           "skein");
                     end loop;
                  end loop;
               end;
            end loop;
         end;
      end loop;
   end Identities;
   procedure Run (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class) is
      pragma Unreferenced (Test);
      R : Replay_Report;
   begin
      --  Given rows, when replayed, then exact values and errors agree.
      R :=
        Replay (Read_File ("tests/fixtures/exact.tsv"), "homfly_polynomial");
      Assert
        (R.Rows = 72 and R.Error_Rows = 9 and R.Failures = 0, "HOMFLY replay");
      R :=
        Replay
          (Read_File ("tests/data/braid_index.tsv"),
           "braid_index_lower_bound");
      Assert (R.Rows = 65 and R.Failures = 0, "braid index replay");
      --  Given split kinks, when z^-13 is needed, then both APIs refuse it.
      declare
         Labels : Integer_Array (0 .. 55);
      begin
         for I in 0 .. 13 loop
            Labels (4 * I .. 4 * I + 3) :=
              [2 * I + 1, 2 * I + 1, 2 * I + 2, 2 * I + 2];
         end loop;
         declare
            D : constant Pd_Code := New_Pd (Labels).Value;
            P : constant Poly_Results.Result := Homfly_Polynomial (D);
            B : constant Bound_Results.Result := Braid_Index_Lower_Bound (D);
         begin
            Assert (not P.Has_Value and then P.Kind = No_Value, "window");
            Assert
              (not B.Has_Value and then B.Kind = No_Value, "bound window");
         end;
      end;
      Identities;
   end Run;
end Check_Homfly;

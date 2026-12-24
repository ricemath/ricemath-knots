with Interfaces;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Alexander;
with Ricemath_Knots.Dehornoy;
with Ricemath_Knots.Bracket;

package body Check_Dehornoy_Bracket is
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package A is new K.Alexander;
   package D is new K.Dehornoy;
   package C is new K.Bracket;
   use K, D;
   use type Interfaces.Integer_64;
   subtype Int is Long_Long_Integer;
   function Image (V : Int) return String
   is (Trim (Int'Image (V), Both));
   function Numbers (S : String) return B.Integer_Array;
   function Numbers (S : String) return B.Integer_Array is
      V     : B.Integer_Array (0 .. S'Length) := [others => 0];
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
   function Flag (V : Boolean) return Replay_Value
   is (Value (if V then "1" else "0"));
   function Word (S : String) return Word_Results.Result;
   function Word (S : String) return Word_Results.Result is
      V : constant B.Integer_Array := Numbers (S);
   begin
      declare
         R : constant B.Word_Results.Result :=
           B.New_Braid (V (0), V (1 .. V'Last));
      begin
         if R.Has_Value then
            return (True, No_Value, 0, 0, R.Value);
         end if;
         return Word_Results.Invalid (R.Fault.Name, R.Fault.Reason);
      end;
   end Word;
   function Pipe (S : String) return Natural
   is (Index (S, "|"));
   function Packed (P : C.Poly_Results.Result) return Replay_Value;
   function Packed (P : C.Poly_Results.Result) return Replay_Value is
      Text : Unbounded_String;
   begin
      if not P.Has_Value then
         return Failed (P.Fault);
      end if;
      Text := To_Unbounded_String (Image (Int (A.Low_Exponent (P.Value))));
      for E in A.Low_Exponent (P.Value) .. A.High_Exponent (P.Value) loop
         Append (Text, ";" & Image (Int (A.Coefficient (P.Value, E))));
      end loop;
      return Value (To_String (Text));
   end Packed;
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      Name : constant String := F (1);
   begin
      if Name in "handle_reduce" | "is_trivial_braid" then
         declare
            W : constant Word_Results.Result := Word (F (4));
         begin
            if not W.Has_Value then
               return Failed (W.Fault);
            end if;
            if Name = "is_trivial_braid" then
               declare
                  R : constant Boolean_Results.Result :=
                    Is_Trivial_Braid (W.Value);
               begin
                  return
                    (if R.Has_Value then Flag (R.Value) else Failed (R.Fault));
               end;
            end if;
            declare
               R    : constant Word_Results.Result := Handle_Reduce (W.Value);
               Text : Unbounded_String;
            begin
               if not R.Has_Value then
                  return Failed (R.Fault);
               end if;
               Text :=
                 To_Unbounded_String (Image (Int (Strand_Count (R.Value))));
               for P in 0 .. Letter_Count (R.Value) - 1 loop
                  Append (Text, ";" & Image (Int (Letter (R.Value, P))));
               end loop;
               return Value (To_String (Text));
            end;
         end;
      elsif Name in "braids_equal" | "sigma_compare" then
         declare
            S   : constant String := F (4);
            Bar : constant Natural := Pipe (S);
            X   : constant Word_Results.Result :=
              Word (S (S'First .. Bar - 1));
            Y   : constant Word_Results.Result := Word (S (Bar + 1 .. S'Last));
         begin
            if not X.Has_Value then
               return Failed (X.Fault);
            elsif not Y.Has_Value then
               return Failed (Y.Fault);
            elsif Name = "braids_equal" then
               declare
                  R : constant Boolean_Results.Result :=
                    Braids_Equal (X.Value, Y.Value);
               begin
                  return
                    (if R.Has_Value then Flag (R.Value) else Failed (R.Fault));
               end;
            end if;
            declare
               R : constant Order_Results.Result :=
                 Sigma_Compare (X.Value, Y.Value);
            begin
               if not R.Has_Value then
                  return Failed (R.Fault);
               end if;
               return
                 Value
                   (case R.Value is
                      when Less    => "-1",
                      when Equal   => "0",
                      when Greater => "1");
            end;
         end;
      end if;
      declare
         P : constant B.Pd_Results.Result := B.New_Pd (Numbers (F (3)));
      begin
         if not P.Has_Value then
            return Failed (P.Fault);
         elsif Name = "kauffman_bracket" then
            return Packed (C.Kauffman_Bracket (P.Value));
         elsif Name = "jones_polynomial" then
            return Packed (C.Jones_Polynomial (P.Value));
         elsif Name = "all_a_state_circles" then
            return Value (Image (Int (C.All_A_State_Circles (P.Value))));
         elsif Name = "all_b_state_circles" then
            return Value (Image (Int (C.All_B_State_Circles (P.Value))));
         elsif Name = "is_plus_adequate" then
            return Flag (C.Is_Plus_Adequate (P.Value));
         else
            return Flag (C.Is_Minus_Adequate (P.Value));
         end if;
      end;
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   function Burau_Text (F : Row) return Replay_Value;
   function Burau_Text (F : Row) return Replay_Value is
      W : constant Word_Results.Result := Word (F (4));
   begin
      if not W.Has_Value then
         return Failed (W.Fault);
      end if;
      declare
         R    : constant Burau_Results.Result := Burau_Matrix (W.Value);
         Text : Unbounded_String;
      begin
         if not R.Has_Value then
            return Failed (R.Fault);
         end if;
         Text := To_Unbounded_String (Image (Int (R.Value.Strands)));
         for P in 0 .. R.Value.Strands**2 - 1 loop
            declare
               E  : constant K.Laurent_Poly := R.Value.Entries (P);
               Lo : constant Integer := A.Low_Exponent (E);
               Hi : constant Integer := A.High_Exponent (E);
            begin
               if A.Coefficient (E, Lo) = 0 then
                  Append (Text, ";0");
               else
                  Append (Text, ";" & Image (Int (Hi - Lo + 1)));
                  Append (Text, ";" & Image (Int (Lo)));
                  for X in Lo .. Hi loop
                     Append (Text, ";" & Image (Int (A.Coefficient (E, X))));
                  end loop;
               end if;
            end;
         end loop;
         return Value (To_String (Text));
      end;
   end Burau_Text;
   procedure Run (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class) is
      pragma Unreferenced (Test);
      Exact : constant Table := Read_File ("tests/fixtures/exact.tsv");
      Adeq  : constant Table := Read_File ("tests/data/adequacy.tsv");
      Bur   : constant Table := Read_File ("tests/data/burau.tsv");
      Names : Row;
      Bad   : Natural := 0;
      Rows  : Natural := 0;
   begin
      --  Given the exact rows, when replayed, then each new function agrees.
      Names.Append ("handle_reduce");
      Names.Append ("is_trivial_braid");
      Names.Append ("braids_equal");
      Names.Append ("sigma_compare");
      Names.Append ("kauffman_bracket");
      Names.Append ("jones_polynomial");
      for Name of Names loop
         Assert (Replay (Exact, Name).Failures = 0, Name & " exact replay");
      end loop;
      --  Given the adequacy rows, when replayed, then circles and flags agree.
      Assert (Replay (Adeq, "all_a_state_circles").Failures = 0, "all A");
      Assert (Replay (Adeq, "all_b_state_circles").Failures = 0, "all B");
      Assert (Replay (Adeq, "is_plus_adequate").Failures = 0, "plus");
      Assert (Replay (Adeq, "is_minus_adequate").Failures = 0, "minus");
      --  Given the Burau rows, when replayed, then each matrix agrees. The
      --  Rust out-buffer error has no Ada form, so that row is skipped.
      for F of Bur.Rows loop
         if F (Column (Bur, "function")) = "burau_matrix"
           and then F (Column (Bur, "error")) = "-"
         then
            Rows := Rows + 1;
            if not Matches_Exact (Bur, F, Burau_Text (F)) then
               Bad := Bad + 1;
            end if;
         end if;
      end loop;
      Assert (Rows = 65 and Bad = 0, "Burau replay");
      --  Given two words of different strands, when compared, then b is bad.
      declare
         X : constant Word_Results.Result := Word ("2:1");
         Y : constant Word_Results.Result := Word ("3:1");
         R : constant Order_Results.Result := Sigma_Compare (X.Value, Y.Value);
      begin
         Assert
           (not R.Has_Value and then R.Fault.Name = "b",
            "strand mismatch is InvalidInput b");
      end;
   end Run;
end Check_Dehornoy_Bracket;

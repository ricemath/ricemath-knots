with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Diagram;
with Ricemath_Knots.Moves;

package body Check_Moves is
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package D is new K.Diagram;
   package M is new K.Moves;
   use M;
   use K;
   use B;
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
         if S (I) = ',' or S (I) = ';' then
            V (N) := Integer'Value (S (First .. I - 1));
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      V (N) := Integer'Value (S (First .. S'Last));
      return V (0 .. N);
   end Numbers;
   function Image (V : Integer) return String
   is (Trim (Integer'Image (V), Both));
   function Ok (V : Integer) return Replay_Value
   is (To_Unbounded_String (Image (V)), To_Unbounded_String ("-"));
   function Bad (Name : String) return Replay_Value
   is (To_Unbounded_String ("-"),
       To_Unbounded_String ("InvalidInput:" & Name));
   function Encode (Pd : Pd_Code) return String;
   function Encode (Pd : Pd_Code) return String is
      S : Unbounded_String :=
        To_Unbounded_String (Image (Crossing_Count (Pd)));
   begin
      for X in 0 .. Crossing_Count (Pd) - 1 loop
         for E of Tuple (Pd, X) loop
            Append (S, " " & Image (E));
         end loop;
         Append
           (S, " " & Image (if Get_Roles (Pd, X).Positive then 1 else -1));
      end loop;
      return To_String (S);
   end Encode;
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      P : constant Pd_Results.Result := New_Pd (Numbers (F (3)));
   begin
      if not P.Has_Value then
         return Bad (P.Fault.Name);
      elsif F (1) = "mirror" then
         return
           (To_Unbounded_String (Encode (Mirror (P.Value))),
            To_Unbounded_String ("-"));
      elsif F (1) = "seifert_circle_count" then
         return Ok (Seifert_Circle_Count (P.Value));
      elsif F (1) = "is_alternating" then
         return Ok (Boolean'Pos (Is_Alternating (P.Value)));
      elsif F (1) = "kink_count" then
         return Ok (Kink_Count (P.Value));
      end if;
      declare
         R : constant M.B.Smooth_Results.Result := Remove_Kinks (P.Value);
      begin
         Assert (R.Has_Value, "remove kinks succeeds");
         return
           (To_Unbounded_String
              (Encode (R.Value.Diagram) & " " & Image (R.Value.Circles)),
            To_Unbounded_String ("-"));
      end;
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   function Closure (N : Integer; W : Integer_Array) return Pd_Code
   is (Braid_Closure (New_Braid (N, W).Value).Value);
   type Diagrams is array (Positive range <>) of Pd_Code;
   Cases : constant Diagrams :=
     [New_Pd ([1 .. 0 => 0]).Value,
      Closure (2, [1]),
      Closure (2, [1, 1]),
      Closure (2, [1, 1, 1]),
      Closure (2, [1, 1, 1, 1]),
      Closure (3, [1, -2, 1, -2]),
      Closure (4, [1, 2, 3, 1, 2, 3])];
   procedure Run (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class) is
      pragma Unreferenced (Test);
      T : Table := Read_File ("tests/fixtures/exact.tsv");
      R : Replay_Report;
   begin
      --  Given fixture rows, when both Real instances replay, then exact values
      --  and named errors agree. All operations are integer, with zero tolerance.
      R := Replay (T, "mirror");
      Assert (R.Rows = 72 and R.Error_Rows = 6 and R.Failures = 0, "mirror");
      R := Replay (T, "seifert_circle_count");
      Assert
        (R.Rows = 72 and R.Error_Rows = 6 and R.Failures = 0,
         "seifert_circle_count");
      R := Replay (T, "is_alternating");
      Assert
        (R.Rows = 72 and R.Error_Rows = 6 and R.Failures = 0,
         "is_alternating");
      T := Read_File ("tests/data/kinks.tsv");
      R := Replay (T, "kink_count");
      Assert (R.Rows > 0 and R.Failures = 0, "kink count replay");
      R := Replay (T, "remove_kinks");
      Assert (R.Rows > 0 and R.Failures = 0, "remove kinks replay");
      --  Given six braid closures and the unknot, when mirrored twice, then the
      --  diagram returns and writhe and linking numbers negate on one mirror.
      for P of Cases loop
         Assert (Mirror (Mirror (P)) = P, "mirror involution");
         Assert (D.Writhe (Mirror (P)) = -D.Writhe (P), "mirror writhe");
         for I in 0 .. D.Component_Count (P) - 1 loop
            for J in 0 .. D.Component_Count (P) - 1 loop
               if I /= J then
                  Assert
                    (D.Linking_Number (Mirror (P), I, J).Value
                     = -D.Linking_Number (P, I, J).Value,
                     "mirror linking");
               end if;
            end loop;
         end loop;
         Assert
           (not Smoothed (P, Crossing_Count (P)).Has_Value, "smooth index");
         Assert
           (not Switched (P, Crossing_Count (P)).Has_Value, "switch index");
      end loop;
      --  Given closed braids, when smoothed at every crossing, then the number
      --  of Seifert circles equals the strand count and negated words mirror.
      for N in 2 .. 4 loop
         declare
            W : constant Integer_Array :=
              (if N = 2
               then [1, 1, 1]
               elsif N = 3
               then [1, -2, 1, -2]
               else [1, 2, 3, 1, 2, 3]);
         begin
            Assert
              (Seifert_Circle_Count (Closure (N, W)) = N, "braid circles");
            Assert
              (Mirror (Closure (N, W)) = Closure (N, [for L of W => -L]),
               "mirror word");
         end;
      end loop;
      for N in 1 .. 5 loop
         Assert
           (Is_Alternating (Closure (2, [1 .. N => 1])), "torus alternating");
         Assert
           (Is_Alternating
              (Closure
                 (3,
                  [for I in 1 .. 2 * N => (if I mod 2 = 1 then 1 else -2)])),
            "alternating word");
      end loop;
      Assert
        (not Is_Alternating (Closure (3, [1, 2, 1, 2, 1, 2, 1, 2])),
         "nonalternating");
   end Run;
end Check_Moves;

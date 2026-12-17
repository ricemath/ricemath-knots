with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Diagram;

procedure Check_Diagram (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class)
is
   pragma Unreferenced (Test);
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package D is new K.Diagram;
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
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      P  : constant Pd_Results.Result := New_Pd (Numbers (F (3)));
      Io : constant Integer_Array := Numbers (F (5));
   begin
      if not P.Has_Value then
         return Bad (P.Fault.Name);
      elsif F (1) = "component_count" then
         return Ok (D.Component_Count (P.Value));
      elsif F (1) = "writhe" then
         return Ok (D.Writhe (P.Value));
      end if;
      declare
         R : constant D.Integer_Results.Result :=
           D.Linking_Number (P.Value, Io (0), Io (1));
      begin
         return (if R.Has_Value then Ok (R.Value) else Bad (R.Fault.Name));
      end;
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   T : constant Table := Read_File ("tests/fixtures/exact.tsv");
   R : Replay_Report;
begin
   --  Given exact fixture rows, when replayed, then values and errors match.
   R := Replay (T, "component_count");
   Assert (R.Rows = 72 and R.Failures = 0, "component_count replay");
   R := Replay (T, "writhe");
   Assert (R.Rows = 72 and R.Failures = 0, "writhe replay");
   R := Replay (T, "linking_number");
   Assert (R.Rows = 208 and R.Failures = 0, "linking_number replay");
   --  Given the Hopf link, when linked, then the Rust doc values hold.
   declare
      Hopf : constant Pd_Code := New_Pd ([3, 2, 4, 1, 2, 3, 1, 4]).Value;
   begin
      Assert (D.Component_Count (Hopf) = 2, "hopf components");
      Assert (D.Linking_Number (Hopf, 0, 1).Value = 1, "hopf linking");
      Assert (D.Component_Of (Hopf, 0) = 0, "edge 0 has no component");
   end;
end Check_Diagram;

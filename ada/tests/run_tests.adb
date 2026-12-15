with Ada.Characters.Latin_1; use Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ada.Strings.Unbounded;  use Ada.Strings.Unbounded;
with Fixture_Support;        use Fixture_Support;
with Ada.Text_IO;
with AUnit.Assertions;       use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Knots;

with AUnit.Test_Suites;
with Ada.Command_Line;
with AUnit.Run;
with AUnit.Reporter.Text;

procedure Run_Tests is
   type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;

   use type Ada.Containers.Count_Type;
   use type Integers.Vector;
   Scratch : constant String := "target/ada/reader-test.tsv";
   Header  : constant String := "function|case|error|o|x@";
   procedure Contains (Text, Part : String);
   procedure Write (Text : String);
   procedure Reject (Text : String; Line : String := "");
   function Evaluate (Item : Row) return Outcome;
   procedure Contains (Text, Part : String) is
   begin
      Assert (Ada.Strings.Fixed.Index (Text, Part) > 0, "missing " & Part);
   end Contains;
   procedure Write (Text : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Scratch);
      Ada.Text_IO.Put
        (File,
         Ada.Strings.Fixed.Translate
           (Text, Ada.Strings.Maps.To_Mapping ("|@~", [HT, LF, CR])));
      Ada.Text_IO.Close (File);
   end Write;
   procedure Reject (Text : String; Line : String := "") is
      Count : Natural;
      pragma Unreferenced (Count);
   begin
      Write (Text);
      Count :=
        (if Line = ""
         then Natural (Exact (Text).Length)
         else Natural (Read (Scratch).Rows.Length));
      Assert (False, "bad input accepted");
   exception
      when E : Fixture_Error =>
         if Line /= "" then
            Contains (Ada.Exceptions.Exception_Message (E), "line " & Line);
         end if;
   end Reject;
   procedure Check_Reader (Test : in out Case_Type);
   procedure Check_Reader (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      T        : constant Table := Read ("tests/fixtures/exact.tsv");
      File     : Ada.Text_IO.File_Type;
      Expected : Natural := 0;
   begin
      --  Given the fixture, when read, then its generated row count agrees.
      --  Go TestFixtureRead independently checks the generated row count.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/fixtures/exact.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Mark : constant Natural := Ada.Strings.Fixed.Index (Line, "; ");
            Last : constant Natural := Ada.Strings.Fixed.Index (Line, " rows");
         begin
            if Line'Length >= 7 and then Line (1 .. 7) = "# file:" then
               Expected := Natural'Value (Line (Mark + 2 .. Last - 1));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert
        (Expected > 0 and Natural (T.Rows.Length) = Expected, "Go row count");
      Assert
        (not T.Rows.Is_Empty and Column (T, "function") = 1, "named column");
      Write ("# comment~@a|b~@nan|~@# skipped@inf|-inf");
      declare
         S : constant Table := Read (Scratch);
      begin
         Assert (S.Rows.Length = 2, "final line without newline");
         Assert (Field (S.Rows.First_Element, 2) = "", "empty field");
         Assert (Field (S.Rows.First_Element, 1) = "nan", "NaN text");
         Assert (Field (S.Rows.Last_Element, 1) = "inf", "positive infinity");
         Assert (Field (S.Rows.Last_Element, 2) = "-inf", "negative infinity");
         Assert (S.Rows.Last_Element.Line = 5, "physical line");
      end;
      Reject ("# comment@a|b@x", "3");
      Reject ("a@x|y", "2");
      Reject ("# comment@", "2");
      Reject (String'(1 => LF), "1");
      Assert (Exact ("-").Is_Empty, "absent exact vector");
      Assert (Exact ("-4;5") = Exact ("-04;+5"), "integer comparison");
      Reject ("");
      Reject (";");
      Reject ("1;");
      Reject ("1;-");
      Reject ("1_0");
      Reject ("16#ff#");
      Reject ("1.0");
      Reject (" 1");
      Reject ("+");
      Reject ("170141183460469231731687303715884105728");
      Reject ("-170141183460469231731687303715884105729");
   end Check_Reader;
   function Evaluate (Item : Row) return Outcome is
      Name : constant String := Field (Item, 2);
   begin
      if Name = "invalid" then
         return
           (Invalid_Input, To_Unbounded_String ("pd"), Integers.Empty_Vector);
      elsif Name = "limit" then
         return (Status => No_Value, others => <>);
      else
         return (Success, Null_Unbounded_String, Exact ("7"));
      end if;
   end Evaluate;
   procedure Check_Replay (Test : in out Case_Type);
   procedure Check_Replay (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      Good : constant String := "f|good|-|7|7@";
   begin
      --  Given exact and error rows, when replayed, then check both routes.
      Write
        (Header & Good & "f|invalid|InvalidInput:pd|-|-@f|limit|NoValue|-|-");
      declare
         R : constant Report := Replay (Read (Scratch), "f", Evaluate'Access);
      begin
         Assert (R.Is_Empty, "exact and error replay");
         Finish (R);
      end;
      --  Given changed O and X, when replayed, then collect both failures.
      Write
        (Header
         & "f|wrong|-|8|9@"
         & Good
         & "f|invalid|InvalidInput:roles|-|-@f|limit|InvalidInput:pd|-|-@"
         & "f|invalid|NoValue|-|-@f|good|NoValue|-|-@f|limit|-|7|-@"
         & "f|limit|unknown|-|-@f|good|-|7|-@");
      declare
         T       : constant Table := Read (Scratch);
         R       : constant Report := Replay (T, "f", Evaluate'Access);
         Missing : constant Report := Replay (T, "absent", Evaluate'Access);
      begin
         Assert (R.Length = 8, "routes and error guards reject");
         Assert (not Missing.Is_Empty, "missing function rejects");
         Contains (R.First_Element, "line 2");
         Finish (R);
         Assert (False, "failed replay accepted");
      exception
         when E : Fixture_Error =>
            Contains (Ada.Exceptions.Exception_Message (E), "route O");
            Contains (Ada.Exceptions.Exception_Message (E), "route X");
      end;
   end Check_Replay;

   procedure Equal (Actual, Expected : Integer; Message : String);

   procedure Equal (Actual, Expected : Integer; Message : String) is
   begin
      AUnit.Assertions.Assert (Actual = Expected, Message);
   end Equal;

   generic
      type Real is digits <>;
   procedure Check_Instance (Test : in out Case_Type);

   procedure Check_Instance (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      package Knots is new Ricemath_Knots (Real);
      use Knots;
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
      package Integer_Results is new Results (Integer);
      Good  : constant Integer_Results.Result := (True, No_Value, 0, 0, 42);
      Bad   : constant Integer_Results.Result :=
        (False, Invalid_Input, 1, 1, (Invalid_Input, 1, 1, "r", "x"));
   begin
      --  Given Cargo.toml, when Version is read, then the versions agree.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         if Ada.Text_IO.Get_Line (File) = "version = """ & Version & """" then
            Found := True;
         end if;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version must equal Cargo.toml");
      --  Given each error variant, when displayed, then Rust text is returned.
      Assert
        (Display ((Invalid_Input, 2, 1, "x", "pd")) = "invalid input pd: x",
         "InvalidInput text");
      Assert (Display ((No_Value, 0, 1, "r")) = "no value: r", "NoValue text");
      Assert
        (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
         "empty invalid input text");
      Assert
        (Display ((No_Value, 0, 0, "")) = "no value: ", "empty no value text");
      --  Given result variants, when read, then only their branch is used.
      Assert (Good.Has_Value and then Good.Value = 42, "success result");
      Assert
        (not Bad.Has_Value and then Display (Bad.Fault) = "invalid input x: r",
         "error result");
      --  Given public constants, when read, then exact Rust values are kept.
      Equal (Max_Crossings, 64, "Max_Crossings");
      Equal (Max_Strands, 16, "Max_Strands");
      Equal (Max_Letters, 64, "Max_Letters");
      Equal (Laurent_Terms, 128, "Laurent_Terms");
      Equal (Poly2_V_Min, -32, "Poly2_V_Min");
      Equal (Poly2_V_Max, 31, "Poly2_V_Max");
      Equal (Poly2_Z_Min, -12, "Poly2_Z_Min");
      Equal (Poly2_Z_Max, 19, "Poly2_Z_Max");
      Equal (Max_Alexander_Crossings, 20, "Max_Alexander_Crossings");
      Equal (Max_Bracket_Crossings, 24, "Max_Bracket_Crossings");
      Equal (Max_Homfly_Crossings, 20, "Max_Homfly_Crossings");
      Equal (Max_Work_Letters, 4096, "Max_Work_Letters");
   end Check_Instance;

   procedure Check_Float is new Check_Instance (Float);
   procedure Check_Long_Float is new Check_Instance (Long_Float);

   package Caller is new AUnit.Test_Caller (Case_Type);

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Float contracts", Check_Float'Access));
      Result.Add_Test
        (Caller.Create ("Long_Float contracts", Check_Long_Float'Access));
      Result.Add_Test (Caller.Create ("fixture reader", Check_Reader'Access));
      Result.Add_Test (Caller.Create ("exact replay", Check_Replay'Access));
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;

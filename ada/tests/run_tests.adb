with Check_Alexander_Braids;
with Check_Colorings;
with Check_Example;
with Check_Diagram;
with Check_Moves;
with Check_Homfly;
with Check_Dehornoy_Bracket;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Knots;
with Ada.Strings.Unbounded;
with Fixture_Reader;

with AUnit.Test_Suites;
with Ada.Command_Line;
with AUnit.Run;
with AUnit.Reporter.Text;

procedure Run_Tests is
   type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;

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
      use AUnit.Assertions;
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

   procedure Check_Fixture (Test : in out Case_Type);

   procedure Check_Fixture (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      use AUnit.Assertions;
      use Fixture_Reader;
      Good : constant Table := Read_File ("tests/fixtures/exact.tsv");
      Tab  : constant Character := ASCII.HT;
      Eol  : constant Character := ASCII.LF;
      Text : constant String :=
        "a" & Tab & "b" & Eol & "# x" & Eol & "1" & Eol;
      Bad  : constant Table := Parse ("t", Text);
   begin
      --  Given exact.tsv, when read, then it has the rows of the Go reader.
      Assert (Good.Ok, "exact.tsv must read");
      Assert (Natural (Good.Rows.Length) = 1853, "row count");
      Assert (Column (Good, "function") > 0, "column function");
      Assert (Column (Good, "nope") = 0, "missing column");
      --  Given a row with a wrong field count, when read, then its line is
      --  named.
      Assert (not Bad.Ok, "bad row must fail");
      Assert
        (Ada.Strings.Unbounded.To_String (Bad.Message)
         = "t: bad row at line 3",
         "error names the line");
      --  Given two texts, when compared, then equal texts match.
      Assert
        (Same_Exact ("1;2", "1;2") and then not Same_Exact ("1", "2"),
         "exact compare");
   end Check_Fixture;

   procedure Check_Reader_Edges (Test : in out Case_Type);

   procedure Check_Reader_Edges (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      use AUnit.Assertions;
      use Fixture_Reader;
      Tab          : constant Character := ASCII.HT;
      Eol          : constant String := ASCII.CR & ASCII.LF;
      T            : constant Table :=
        Parse
          ("crlf",
           "# comment"
           & Eol
           & "a"
           & Tab
           & "b"
           & Eol
           & Tab
           & ""
           & Eol
           & "left"
           & Tab
           & "right");
      Empty_Header : constant Table := Parse ("empty", ASCII.LF & "a");
      No_Header    : constant Table := Parse ("comments", "# only" & ASCII.LF);
   begin
      --  Given CRLF and empty fields, when parsed, then fields stay intact.
      Assert (T.Ok and then Natural (T.Rows.Length) = 2, "CRLF row count");
      Assert (Column (T, "b") = 2, "CRLF column");
      Assert
        (T.Rows (1) (1) = "" and then T.Rows (1) (2) = "", "empty fields");
      Assert (T.Rows (2) (2) = "right", "final line without newline");
      --  Given missing headers, when parsed, then an error is returned.
      Assert (not Empty_Header.Ok, "empty header must fail");
      Assert (not No_Header.Ok, "comment-only input must fail");
      Assert (not Parse ("empty", "").Ok, "empty input must fail");
      Assert
        (not Read_File ("target/ada/absent-fixture.tsv").Ok,
         "missing file must fail");
   end Check_Reader_Edges;

   procedure Check_Replay (Test : in out Case_Type);

   procedure Check_Replay (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      use AUnit.Assertions;
      use Fixture_Reader;
      use Ada.Strings.Unbounded;
      T       : constant Table := Read_File ("tests/fixtures/exact.tsv");
      Corrupt : Boolean := False;
      function Evaluate (Fields : Row) return Replay_Value;
      function Evaluate (Fields : Row) return Replay_Value is
      begin
         return
           (Value =>
              To_Unbounded_String
                (if Corrupt then "wrong" else Fields (Column (T, "o"))),
            Error => To_Unbounded_String (Fields (Column (T, "error"))));
      end Evaluate;
      function Replay is new Replay_Exact (Evaluate);
      Good    : constant Replay_Report := Replay (T, "writhe");
      Bad     : Replay_Report;
      Fields  : Row := T.Rows (1);
   begin
      --  Given oracle output, when replayed, then O and available X agree.
      Assert (Good.Rows > 0 and then Good.Failures = 0, "correct replay");
      Corrupt := True;
      Bad := Replay (T, "writhe");
      --  Given wrong output, when replayed, then each value row fails.
      Assert (Bad.Failures = Bad.Rows - Bad.Error_Rows, "wrong replay");
      Assert (Replay (T, "absent function").Failures > 0, "empty replay");
      Assert
        (Replay (Parse ("bad", ""), "writhe").Failures > 0, "invalid table");
      Fields.Replace_Element (Column (T, "error"), "InvalidInput:pd");
      Assert
        (Matches_Exact
           (T,
            Fields,
            (To_Unbounded_String ("-"),
             To_Unbounded_String ("InvalidInput:pd"))),
         "expected error");
      Assert
        (not Matches_Exact
               (T,
                Fields,
                (To_Unbounded_String ("-"),
                 To_Unbounded_String ("InvalidInput:letters"))),
         "error name");
      Fields.Replace_Element (Column (T, "error"), "-");
      Fields.Replace_Element (Column (T, "x"), "wrong");
      Assert
        (not Matches_Exact
               (T,
                Fields,
                (To_Unbounded_String (Fields (Column (T, "o"))),
                 To_Unbounded_String ("-"))),
         "route X is checked");
   end Check_Replay;

   procedure Check_All_Replays (Test : in out Case_Type);

   procedure Check_All_Replays (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      use Fixture_Reader;
      use Ada.Strings.Unbounded;
      T                           : constant Table :=
        Read_File ("tests/fixtures/exact.tsv");
      Names                       : Row;
      Total                       : Replay_Report;
      Expected_Errors, Expected_X : Natural := 0;
      function Evaluate (Fields : Row) return Replay_Value;
      function Evaluate (Fields : Row) return Replay_Value is
      begin
         return
           (To_Unbounded_String (Fields (Column (T, "o"))),
            To_Unbounded_String (Fields (Column (T, "error"))));
      end Evaluate;
      function Replay is new Replay_Exact (Evaluate);
   begin
      --  Given every function, when replayed, then all rows are checked once.
      for Fields of T.Rows loop
         if not Names.Contains (Fields (Column (T, "function"))) then
            Names.Append (Fields (Column (T, "function")));
         end if;
         if Fields (Column (T, "error")) /= "-" then
            Expected_Errors := Expected_Errors + 1;
         elsif Fields (Column (T, "x")) /= "-" then
            Expected_X := Expected_X + 1;
         end if;
      end loop;
      for Name of Names loop
         declare
            R : constant Replay_Report := Replay (T, Name);
         begin
            AUnit.Assertions.Assert (R.Failures = 0, Name & " replay");
            Total.Rows := Total.Rows + R.Rows;
            Total.Error_Rows := Total.Error_Rows + R.Error_Rows;
            Total.X_Rows := Total.X_Rows + R.X_Rows;
         end;
      end loop;
      AUnit.Assertions.Assert
        (Total.Rows = Natural (T.Rows.Length)
         and then Total.Error_Rows = Expected_Errors
         and then Total.X_Rows = Expected_X,
         "replay coverage counts");
   end Check_All_Replays;

   procedure Check_Float is new Check_Instance (Float);
   procedure Check_Long_Float is new Check_Instance (Long_Float);

   procedure Modules_Float is new Check_Alexander_Braids (Float);
   procedure Modules_Long is new Check_Alexander_Braids (Long_Float);
   procedure Colors_Float is new Check_Colorings (Float);
   procedure Colors_Long is new Check_Colorings (Long_Float);
   procedure Diagram_Float is new Check_Diagram (Float);
   procedure Diagram_Long is new Check_Diagram (Long_Float);
   package Moves_Float is new Check_Moves (Float);
   package Moves_Long is new Check_Moves (Long_Float);
   package Dehornoy_Float is new Check_Dehornoy_Bracket (Float);
   package Dehornoy_Long is new Check_Dehornoy_Bracket (Long_Float);
   package Homfly_Float is new Check_Homfly (Float);
   package Homfly_Long is new Check_Homfly (Long_Float);
   procedure Check_Modules (Test : in out Case_Type);
   procedure Check_Modules (Test : in out Case_Type) is
   begin
      Check_Example.Run (Test);
      Dehornoy_Float.Run (Test);
      Dehornoy_Long.Run (Test);
      Homfly_Float.Run (Test);
      Homfly_Long.Run (Test);
      Moves_Float.Run (Test);
      Moves_Long.Run (Test);
      Diagram_Float (Test);
      Diagram_Long (Test);
      Modules_Float (Test);
      Modules_Long (Test);
      Colors_Float (Test);
      Colors_Long (Test);
   end Check_Modules;

   package Caller is new AUnit.Test_Caller (Case_Type);

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Float contracts", Check_Float'Access));
      Result.Add_Test
        (Caller.Create ("Long_Float contracts", Check_Long_Float'Access));
      Result.Add_Test (Caller.Create ("Fixture reader", Check_Fixture'Access));
      Result.Add_Test
        (Caller.Create ("Reader edge cases", Check_Reader_Edges'Access));
      Result.Add_Test (Caller.Create ("Exact replay", Check_Replay'Access));
      Result.Add_Test
        (Caller.Create
           ("All fixture replay routes", Check_All_Replays'Access));
      Result.Add_Test
        (Caller.Create
           ("Alexander, braids and colorings", Check_Modules'Access));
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

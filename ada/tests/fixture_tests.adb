with Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Support;       use Fixture_Support;

package body Fixture_Tests
  with SPARK_Mode => On
is
   use type Ada.Containers.Count_Type;
   use type Strings.Vector;
   use type Rows.Vector;
   use type Integers.Vector;

   procedure Write (Text : String);
   procedure Reject (Text : String; Line : String);
   function Evaluate (Item : Row) return Outcome;
   procedure Reject_Integer (Text : String);
   Tab     : constant Character := Ada.Characters.Latin_1.HT;
   Scratch : constant String := "target/ada/reader-test.tsv";

   procedure Write (Text : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Scratch);
      Ada.Text_IO.Put (File, Text);
      Ada.Text_IO.Close (File);
   end Write;

   procedure Reject (Text : String; Line : String) is
      Accepted : Boolean := False;
   begin
      Write (Text);
      begin
         declare
            T : constant Table := Read (Scratch);
            pragma Unreferenced (T);
         begin
            Accepted := True;
         end;
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line " & Line)
               > 0,
               "bad row must name its physical line");
      end;
      Assert (not Accepted, "bad fixture accepted");
   end Reject;

   procedure Reject_Integer (Text : String) is
      Accepted : Boolean := False;
   begin
      begin
         declare
            Values : constant Integers.Vector := Exact (Text);
            pragma Unreferenced (Values);
         begin
            Accepted := True;
         end;
      exception
         when Fixture_Error =>
            null;
      end;
      Assert (not Accepted, "invalid decimal accepted: " & Text);
   end Reject_Integer;

   procedure Check_Reader (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      LF       : constant Character := Ada.Characters.Latin_1.LF;
      CR       : constant Character := Ada.Characters.Latin_1.CR;
      T        : constant Table := Read ("tests/fixtures/exact.tsv");
      G        : constant Table := Read ("go/testdata/fixtures/exact.tsv");
      File     : Ada.Text_IO.File_Type;
      Expected : Natural := 0;
   begin
      --  Given both fixture copies, when read, then all rows agree.
      --  Go TestFixtureRead independently checks this generator row count.
      Assert (T.Columns = G.Columns and T.Rows = G.Rows, "Go fixture copy");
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
        (Expected > 0 and then Natural (T.Rows.Length) = Expected,
         "generator row count, also checked by the Go reader");
      Assert (Column (T, "function") = 1, "named column");
      --  Given CRLF, comments and empty fields, when read, then text survives.
      Write
        ("# comment"
         & CR
         & LF
         & "a"
         & Tab
         & "b"
         & CR
         & LF
         & "nan"
         & Tab
         & CR
         & LF
         & "# skipped"
         & LF
         & "inf"
         & Tab
         & "-inf");
      declare
         Small : constant Table := Read (Scratch);
      begin
         Assert (Small.Rows.Length = 2, "final line without newline");
         Assert (Field (Small.Rows.First_Element, 2) = "", "empty field");
         Assert (Field (Small.Rows.First_Element, 1) = "nan", "NaN text");
         Assert (Field (Small.Rows.Last_Element, 2) = "-inf", "infinity text");
         Assert (Small.Rows.Last_Element.Line = 5, "physical line");
      end;
      Reject ("# comment" & LF & "a" & Tab & "b" & LF & "x", "3");
      Reject ("a" & LF & "x" & Tab & "y", "2");
      Reject ("# comment" & LF, "2");
      Reject (String'(1 => LF), "1");
      Assert (Exact ("-").Is_Empty, "absent exact vector");
      Assert (Exact ("-4;5") = Exact ("-04;+5"), "integer comparison");
      Assert
        (Exact
           (Ada.Strings.Fixed.Trim
              (Integer_Value'Image (Integer_Value'First), Ada.Strings.Both))
           .Length
         = 1,
         "signed 128-bit minimum");
      Assert
        (Exact
           (Ada.Strings.Fixed.Trim
              (Integer_Value'Image (Integer_Value'Last), Ada.Strings.Both))
           .Length
         = 1,
         "signed 128-bit maximum");
   end Check_Reader;

   function Evaluate (Item : Row) return Outcome is
      Name : constant String := Field (Item, 2);
   begin
      if Name = "invalid" then
         return
           (Status => Invalid_Input,
            Name   => To_Unbounded_String ("pd"),
            Values => <>);
      elsif Name = "limit" then
         return (Status => No_Value, others => <>);
      else
         return (Success, Null_Unbounded_String, Exact ("7"));
      end if;
   end Evaluate;

   procedure Check_Guards (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      LF     : constant Character := Ada.Characters.Latin_1.LF;
      Header : constant String :=
        "function" & Tab & "case" & Tab & "error" & Tab & "o" & Tab & "x" & LF;
      function Line (Name, Error, O, X : String) return String;
      function Line (Name, Error, O, X : String) return String
      is ("f" & Tab & Name & Tab & Error & Tab & O & Tab & X & LF);
   begin
      --  Given malformed decimals, when parsed, then each is rejected.
      Reject_Integer ("");
      Reject_Integer (";");
      Reject_Integer ("1;");
      Reject_Integer ("1;-");
      Reject_Integer ("1_0");
      Reject_Integer ("16#ff#");
      Reject_Integer ("1.0");
      Reject_Integer (" 1");
      Reject_Integer ("+");
      Reject_Integer ("170141183460469231731687303715884105728");
      Reject_Integer ("-170141183460469231731687303715884105729");
      --  Given wrong error kinds or names, when replayed, then all fail.
      Write
        (Header
         & Line ("invalid", "InvalidInput:roles", "-", "-")
         & Line ("limit", "InvalidInput:pd", "-", "-")
         & Line ("invalid", "NoValue", "-", "-")
         & Line ("good", "NoValue", "-", "-")
         & Line ("limit", "-", "7", "-")
         & Line ("good", "-", "7", "-")
         & Line ("limit", "unknown", "-", "-"));
      declare
         R : constant Report := Replay (Read (Scratch), "f", Evaluate'Access);
      begin
         Assert
           (R.Rows = 7 and R.Failures.Length = 6 and R.X_Rows = 0,
            "error guards and absent X");
      end;
      --  Given an unknown column, when requested, then fail explicitly.
      declare
         T     : constant Table := Read (Scratch);
         Index : Positive;
         pragma Unreferenced (Index);
      begin
         Index := Column (T, "missing");
         Assert (False, "unknown column accepted");
      exception
         when Fixture_Error =>
            null;
      end;
   end Check_Guards;

   procedure Check_Replay (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      LF     : constant Character := Ada.Characters.Latin_1.LF;
      Header : constant String :=
        "function" & Tab & "case" & Tab & "error" & Tab & "o" & Tab & "x" & LF;
      Good   : constant String :=
        "f" & Tab & "good" & Tab & "-" & Tab & "7" & Tab & "7" & LF;
      Bad    : constant String :=
        "f" & Tab & "wrong" & Tab & "-" & Tab & "8" & Tab & "9" & LF;
   begin
      --  Given exact and error rows, when replayed, then check both routes.
      Write
        (Header
         & Good
         & "f"
         & Tab
         & "invalid"
         & Tab
         & "InvalidInput:pd"
         & Tab
         & "-"
         & Tab
         & "-"
         & LF
         & "f"
         & Tab
         & "limit"
         & Tab
         & "NoValue"
         & Tab
         & "-"
         & Tab
         & "-");
      declare
         R : constant Report := Replay (Read (Scratch), "f", Evaluate'Access);
      begin
         Assert
           (R.Rows = 3
            and R.Error_Rows = 2
            and R.X_Rows = 1
            and R.Failures.Is_Empty,
            "exact and error replay");
         Finish (R);
      end;
      --  Given changed O and X, when replayed, then collect both failures.
      Write (Header & Bad & Good);
      declare
         T       : constant Table := Read (Scratch);
         R       : constant Report := Replay (T, "f", Evaluate'Access);
         Missing : constant Report := Replay (T, "absent", Evaluate'Access);
      begin
         Assert (R.Rows = 2 and R.Failures.Length = 2, "both routes reject");
         Assert (not Missing.Failures.Is_Empty, "missing function rejects");
         Assert
           (Ada.Strings.Fixed.Index
              (To_String (R.Failures.First_Element), "line 2")
            > 0,
            "replay failure names line");
         begin
            Finish (R);
            Assert (False, "failed replay accepted");
         exception
            when E : Fixture_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "route O")
                  > 0
                  and then Ada.Strings.Fixed.Index
                             (Ada.Exceptions.Exception_Message (E), "route X")
                           > 0,
                  "all failed rows reported");
         end;
      end;
   end Check_Replay;
end Fixture_Tests;

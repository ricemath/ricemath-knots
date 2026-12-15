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
   LF      : constant Character := Ada.Characters.Latin_1.LF;
   Scratch : constant String := "target/ada/reader-test.tsv";
   Header  : constant String := "function|case|error|o|x" & LF;
   procedure Write (Text : String);
   procedure Reject (Text : String; Line : String);
   procedure Reject_Integer (Text : String);
   function Evaluate (Item : Row) return Outcome;
   procedure Write (Text : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Scratch);
      for C of Text loop
         Ada.Text_IO.Put
           (File, (if C = '|' then Ada.Characters.Latin_1.HT else C));
      end loop;
      Ada.Text_IO.Close (File);
   end Write;
   procedure Reject (Text : String; Line : String) is
   begin
      Write (Text);
      declare
         T : constant Table := Read (Scratch);
         pragma Unreferenced (T);
      begin
         Assert (False, "bad fixture accepted");
      end;
   exception
      when E : Fixture_Error =>
         Assert
           (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line " & Line)
            > 0,
            "bad row must name its physical line");
   end Reject;
   procedure Reject_Integer (Text : String) is
      Values : Integers.Vector;
   begin
      Values := Exact (Text);
      Assert (False, "invalid decimal accepted: " & Text);
   exception
      when Fixture_Error =>
         null;
   end Reject_Integer;
   procedure Check_Reader (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      T  : constant Table := Read ("tests/fixtures/exact.tsv");
      G  : constant Table := Read ("go/testdata/fixtures/exact.tsv");
      CR : constant Character := Ada.Characters.Latin_1.CR;
      type Bounds is array (Boolean) of Integer_Value;
   begin
      --  Given both fixture copies, when read, then all rows agree.
      --  Go TestFixtureRead independently checks the generated row count.
      Assert (T.Columns = G.Columns and T.Rows = G.Rows, "Go fixture copy");
      Assert
        (not T.Rows.Is_Empty and Column (T, "function") = 1, "named column");
      Write
        ("# comment"
         & CR
         & LF
         & "a|b"
         & CR
         & LF
         & "nan|"
         & CR
         & LF
         & "# skipped"
         & LF
         & "inf|-inf");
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
      Reject ("# comment" & LF & "a|b" & LF & "x", "3");
      Reject ("a" & LF & "x|y", "2");
      Reject ("# comment" & LF, "2");
      Reject (String'(1 => LF), "1");
      Assert (Exact ("-").Is_Empty, "absent exact vector");
      Assert (Exact ("-4;5") = Exact ("-04;+5"), "integer comparison");
      for Value of Bounds'(Integer_Value'First, Integer_Value'Last) loop
         Assert
           (Exact
              (Ada.Strings.Fixed.Trim
                 (Integer_Value'Image (Value), Ada.Strings.Both))
              .Length
            = 1,
            "signed 128-bit bounds");
      end loop;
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
   procedure Check_Guards (Test : in out Case_Type) is
      pragma Unreferenced (Test);
   begin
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
      Write
        (Header
         & "f|invalid|InvalidInput:roles|-|-"
         & LF
         & "f|limit|InvalidInput:pd|-|-"
         & LF
         & "f|invalid|NoValue|-|-"
         & LF
         & "f|good|NoValue|-|-"
         & LF
         & "f|limit|-|7|-"
         & LF
         & "f|good|-|7|-"
         & LF
         & "f|limit|unknown|-|-"
         & LF);
      declare
         T     : constant Table := Read (Scratch);
         R     : constant Report := Replay (T, "f", Evaluate'Access);
         Index : Positive;
         pragma Unreferenced (Index);
      begin
         Assert
           (R.Rows = 7 and R.Failures.Length = 6 and R.X_Rows = 0,
            "error guards and absent X");
         Index := Column (T, "missing");
         Assert (False, "unknown column accepted");
      exception
         when Fixture_Error =>
            null;
      end;
   end Check_Guards;
   procedure Check_Replay (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      Good : constant String := "f|good|-|7|7" & LF;
   begin
      --  Given exact and error rows, when replayed, then check both routes.
      Write
        (Header
         & Good
         & "f|invalid|InvalidInput:pd|-|-"
         & LF
         & "f|limit|NoValue|-|-");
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
      Write (Header & "f|wrong|-|8|9" & LF & Good);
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
   end Check_Replay;
end Fixture_Tests;

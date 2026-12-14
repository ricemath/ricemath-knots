with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Support
  with SPARK_Mode => On
is
   use type Ada.Containers.Count_Type;
   use type Integers.Vector;

   function Split (Text : String; Separator : Character) return Strings.Vector;
   function Location (Path : String; Line : Positive) return String;
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive);
   function Error_OK (Expected : String; Got : Outcome) return Boolean;
   procedure Check_Row
     (Data : Table; Item : Row; Got : Outcome; Result : in out Report);

   function Split (Text : String; Separator : Character) return Strings.Vector
   is
      Result : Strings.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (Start .. Text'Last)));
      return Result;
   end Split;

   function Location (Path : String; Line : Positive) return String
   is (Path
       & " line "
       & Ada.Strings.Fixed.Trim (Positive'Image (Line), Ada.Strings.Both));

   procedure Add_Line (Data : in out Table; Text : String; Line : Positive) is
      Last : Natural := Text'Last;
   begin
      if Last >= Text'First and then Text (Last) = Ada.Characters.Latin_1.CR
      then
         Last := Last - 1;
      end if;
      if Last >= Text'First and then Text (Text'First) = '#' then
         return;
      end if;
      declare
         Fields  : constant Strings.Vector :=
           Split (Text (Text'First .. Last), Ada.Characters.Latin_1.HT);
         At_Line : constant String := Location (To_String (Data.Name), Line);
      begin
         if Data.Columns.Is_Empty then
            if Last < Text'First then
               raise Fixture_Error with At_Line & ": empty header";
            end if;
            Data.Columns := Fields;
         elsif Fields.Length /= Data.Columns.Length then
            raise Fixture_Error with At_Line & ": wrong field count";
         else
            Data.Rows.Append (Row'(Fields, Line));
         end if;
      end;
   end Add_Line;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Positive := 1;
   begin
      Result.Name := To_Unbounded_String (Path);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Add_Line (Result, Ada.Text_IO.Get_Line (File), Line);
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Location (Path, Line) & ": no column line";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (Data : Table; Name : String) return Positive is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if To_String (Data.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      raise Fixture_Error with To_String (Data.Name) & ": no column " & Name;
   end Column;

   function Field (Item : Row; Index : Positive) return String
   is (To_String (Item.Fields (Index)));

   function Exact (Text : String) return Integers.Vector is
      Result : Integers.Vector;
   begin
      if Text = "-" then
         return Result;
      end if;
      for Part of Split (Text, ';') loop
         declare
            Token : constant String := To_String (Part);
            First : Positive := Token'First;
         begin
            --  TSV integers have decimal digits, without underscores or bases.
            if Token'Length = 0 then
               raise Constraint_Error;
            end if;
            if Token (First) = '-' or else Token (First) = '+' then
               First := First + 1;
            end if;
            if First > Token'Last then
               raise Constraint_Error;
            end if;
            for I in First .. Token'Last loop
               if Token (I) not in '0' .. '9' then
                  raise Constraint_Error;
               end if;
            end loop;
            Result.Append (Integer_Value'Value (Token));
         end;
      end loop;
      return Result;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad exact integer vector: " & Text;
   end Exact;

   function Error_OK (Expected : String; Got : Outcome) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      if Expected = "NoValue" then
         return Got.Status = No_Value;
      elsif Expected'Length >= Prefix'Length
        and then Expected
                   (Expected'First .. Expected'First + Prefix'Length - 1)
                 = Prefix
      then
         return
           Got.Status = Invalid_Input
           and then To_String (Got.Name)
                    = Expected
                        (Expected'First + Prefix'Length .. Expected'Last);
      end if;
      return False;
   end Error_OK;

   procedure Check_Row
     (Data : Table; Item : Row; Got : Outcome; Result : in out Report)
   is
      Want   : constant String := Field (Item, Column (Data, "error"));
      At_Row : constant String :=
        Location (To_String (Data.Name), Item.Line)
        & " case="
        & Field (Item, Column (Data, "case"));
      procedure Fail (Reason : String);

      procedure Fail (Reason : String) is
      begin
         Result.Failures.Append (To_Unbounded_String (At_Row & ": " & Reason));
      end Fail;
   begin
      if Want /= "-" then
         Result.Error_Rows := Result.Error_Rows + 1;
         if not Error_OK (Want, Got) then
            Fail ("expected " & Want);
         end if;
      elsif Got.Status /= Success then
         Fail ("expected a value");
      else
         if Got.Values /= Exact (Field (Item, Column (Data, "o"))) then
            Fail ("route O differs");
         end if;
         declare
            X : constant String := Field (Item, Column (Data, "x"));
         begin
            if X /= "-" then
               Result.X_Rows := Result.X_Rows + 1;
               if Got.Values /= Exact (X) then
                  Fail ("route X differs");
               end if;
            end if;
         end;
      end if;
   end Check_Row;

   procedure Finish (Result : Report) is
      Message : Unbounded_String := To_Unbounded_String ("failed rows:");
   begin
      if not Result.Failures.Is_Empty then
         for Failure of Result.Failures loop
            Append (Message, Ada.Characters.Latin_1.LF);
            Append (Message, Failure);
         end loop;
         raise Fixture_Error with To_String (Message);
      end if;
   end Finish;

   function Replay
     (Data     : Table;
      Name     : String;
      Evaluate : not null access function (Item : Row) return Outcome)
      return Report
   is
      Result          : Report;
      Function_Column : constant Positive := Column (Data, "function");
   begin
      for Item of Data.Rows loop
         if Field (Item, Function_Column) = Name then
            Result.Rows := Result.Rows + 1;
            Check_Row (Data, Item, Evaluate (Item), Result);
         end if;
      end loop;
      if Result.Rows = 0 then
         Result.Failures.Append (To_Unbounded_String ("no rows of " & Name));
      end if;
      return Result;
   end Replay;
end Fixture_Support;

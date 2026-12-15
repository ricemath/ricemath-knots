with Ada.Characters.Latin_1;
with Ada.Text_IO;

package body Fixture_Reader
  with SPARK_Mode => Off  --  uses file I/O and containers
is
   use Ada.Strings.Unbounded;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   use type Ada.Containers.Count_Type;

   procedure Split (Line : String; Fields : in out Row);

   procedure Split (Line : String; Fields : in out Row) is
      First : Positive := Line'First;
   begin
      Fields.Clear;
      for I in Line'Range loop
         if Line (I) = Tab then
            Fields.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Fields.Append (Line (First .. Line'Last));
   end Split;

   function Parse (Name, Text : String) return Table is
      Result  : Table;
      Start   : Positive := Text'First;
      Line_No : Natural := 0;
      Fields  : Row;

      procedure Take (Line : String);

      procedure Take (Line : String) is
      begin
         Line_No := Line_No + 1;
         if not Result.Ok
           or else (Line'Length > 0 and then Line (Line'First) = '#')
         then
            return;
         end if;
         Split (Line, Fields);
         if Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Fields.Length /= Result.Columns.Length then
            Result.Ok := False;
            Result.Message :=
              To_Unbounded_String
                (Name & ": bad row at line" & Natural'Image (Line_No));
         else
            Result.Rows.Append (Fields);
         end if;
      end Take;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Take (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Take (Text (Start .. Text'Last));
      end if;
      if Result.Ok and then Result.Columns.Is_Empty then
         Result.Ok := False;
         Result.Message := To_Unbounded_String (Name & ": no column line");
      end if;
      return Result;
   end Parse;

   function Read_File (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append
           (Text, Ada.Text_IO.Get_Line (File) & Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, To_String (Text));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         return
           (Ok      => False,
            Message => To_Unbounded_String (Path & ": cannot open"),
            others  => <>);
   end Read_File;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Same_Exact (Got, Want : String) return Boolean
   is (Got = Want);
end Fixture_Reader;

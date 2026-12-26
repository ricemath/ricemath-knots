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
      goto Done;
      <<Done>>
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
         if Line'Length > 0
           and then Line (Line'Last) = Ada.Characters.Latin_1.CR
         then
            Split (Line (Line'First .. Line'Last - 1), Fields);
         else
            Split (Line, Fields);
         end if;
         if Result.Columns.Is_Empty then
            if Fields.Length = 1 and then Fields (1) = "" then
               Result.Ok := False;
               Result.Message :=
                 To_Unbounded_String
                   (Name & ": empty header at line" & Natural'Image (Line_No));
            else
               Result.Columns := Fields;
            end if;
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
   function Matches_Exact
     (T : Table; Fields : Row; Got : Replay_Value) return Boolean
   is
      Ce : constant Natural := Column (T, "error");
      Co : constant Natural := Column (T, "o");
      Cx : constant Natural := Column (T, "x");
   begin
      if not T.Ok
        or else Fields.Length /= T.Columns.Length
        or else Ce = 0
        or else Co = 0
        or else Cx = 0
      then
         return False;
      end if;
      if Fields (Ce) /= "-" then
         return To_String (Got.Error) = Fields (Ce);
      end if;
      return
        To_String (Got.Error) = "-"
        and then Same_Exact (To_String (Got.Value), Fields (Co))
        and then (Fields (Cx) = "-"
                  or else Same_Exact (To_String (Got.Value), Fields (Cx)));
   end Matches_Exact;

   function Replay_Exact
     (T : Table; Function_Name : String) return Replay_Report
   is
      Report : Replay_Report;
      Cf     : constant Natural := Column (T, "function");
      Ce     : constant Natural := Column (T, "error");
      Co     : constant Natural := Column (T, "o");
      Cx     : constant Natural := Column (T, "x");
   begin
      if not T.Ok or else Cf = 0 or else Ce = 0 or else Co = 0 or else Cx = 0
      then
         Report.Failures := 1;
         return Report;
      end if;
      for Fields of T.Rows loop
         if Fields.Length /= T.Columns.Length then
            Report.Failures := Report.Failures + 1;
         elsif Fields (Cf) = Function_Name then
            Report.Rows := Report.Rows + 1;
            if Fields (Ce) /= "-" then
               Report.Error_Rows := Report.Error_Rows + 1;
            elsif Fields (Cx) /= "-" then
               Report.X_Rows := Report.X_Rows + 1;
            end if;
            if not Matches_Exact (T, Fields, Evaluate (Fields)) then
               Report.Failures := Report.Failures + 1;
            end if;
         end if;
      end loop;
      if Report.Rows = 0 then
         Report.Failures := Report.Failures + 1;
      end if;
      return Report;
   end Replay_Exact;
end Fixture_Reader;

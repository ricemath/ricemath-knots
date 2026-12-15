with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with Knots_Example;

package body Check_Example is
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use Line_Vectors;

   function Read_Lines (Name : String) return Vector;
   function Read_Lines (Name : String) return Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Split (Text : String) return Vector;
   function Split (Text : String) return Vector is
      Result : Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   --  Compare the lines after Fence in Page with Expected; name the line.
   procedure Compare
     (Page : Vector; After : String; Fence : String; Expected : Vector);
   procedure Compare
     (Page : Vector; After : String; Fence : String; Expected : Vector)
   is
      Start : Natural := 0;
   begin
      for I in Page.First_Index .. Page.Last_Index loop
         if Start = 0 and then Page (I) = After then
            Start := I;
         end if;
      end loop;
      Assert (Start > 0, "docs/ada.md has no line " & After);
      Assert (Page (Start + 1) = Fence, "docs/ada.md: no " & Fence & " block");
      for N in 1 .. Natural (Expected.Length) loop
         declare
            Doc : constant String := Page (Start + 1 + N);
         begin
            Assert
              (Doc = Expected (N),
               "docs/ada.md line"
               & Natural'Image (Start + 1 + N)
               & " differs: expected '"
               & Expected (N)
               & "' found '"
               & Doc
               & "'");
         end;
      end loop;
      Assert
        (Page (Start + 2 + Natural (Expected.Length)) = "```",
         "docs/ada.md line"
         & Natural'Image (Start + 2 + Natural (Expected.Length))
         & ": the block must end here");
   end Compare;

   --  Every public function of a spec must have a section or a code name.
   procedure Check_Functions (Page : Vector; Spec : String);
   procedure Check_Functions (Page : Vector; Spec : String) is
      Source : constant Vector := Read_Lines ("ada/src/" & Spec & ".ads");
      Key    : constant String := "   function ";
   begin
      for Line of Source loop
         if Line'Length > Key'Length
           and then Line (Line'First .. Line'First + Key'Length - 1) = Key
         then
            declare
               Rest : constant String :=
                 Line (Line'First + Key'Length .. Line'Last);
               Stop : Natural := Rest'First;
               Found : Boolean := False;
            begin
               while Stop <= Rest'Last and then Rest (Stop) /= ' ' loop
                  Stop := Stop + 1;
               end loop;
               for Doc of Page loop
                  if Doc = "### " & Rest (Rest'First .. Stop - 1)
                    or else Ada.Strings.Fixed.Index
                              (Doc, "`" & Rest (Rest'First .. Stop - 1) & "`")
                            > 0
                  then
                     Found := True;
                  end if;
               end loop;
               Assert
                 (Found,
                  "docs/ada.md lacks function "
                  & Rest (Rest'First .. Stop - 1));
            end;
         end if;
      end loop;
   end Check_Functions;

   procedure Run (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class) is
      pragma Unreferenced (Test);
      Page   : constant Vector := Read_Lines ("docs/ada.md");
      Output : Unbounded_String;
   begin
      --  Given docs/ada.md, when the example is run, then code and output
      --  equal the page and a changed line is named.
      Knots_Example.Run (Output);
      Compare
        (Page,
         "<!-- source of ada/examples/knots_example.adb -->",
         "```ada",
         Read_Lines ("ada/examples/knots_example.adb"));
      Compare
        (Page,
         "<!-- expected output of ada/examples/knots_example.adb -->",
         "```text",
         Split (To_String (Output)));
      --  Given each package spec, when read, then docs/ada.md names each
      --  public function.
      for Spec of
        [To_Unbounded_String ("ricemath_knots-alexander"),
         To_Unbounded_String ("ricemath_knots-braids"),
         To_Unbounded_String ("ricemath_knots-colorings"),
         To_Unbounded_String ("ricemath_knots-diagram"),
         To_Unbounded_String ("ricemath_knots-homfly"),
         To_Unbounded_String ("ricemath_knots-moves")]
      loop
         Check_Functions (Page, To_String (Spec));
      end loop;
      Assert (Ada.Strings.Fixed.Index (To_String (Output), "invalid") > 0,
              "the example shows one error");
   end Run;
end Check_Example;

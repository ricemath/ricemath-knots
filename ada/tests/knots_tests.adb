with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Knots;

package body Knots_Tests is
   type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;

   generic
      type Real is digits <>;
   procedure Check_Instance;

   procedure Check_Instance is
      package Knots is new Ricemath_Knots (Real);
      use Knots;
      use AUnit.Assertions;
      File : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then the versions agree.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         if Ada.Text_IO.Get_Line (File) = "version = """ & Version & """"
         then
            Found := True;
         end if;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version must equal Cargo.toml");
      --  Given each error variant, when displayed, then Rust text is returned.
      Assert (Display ((Invalid_Input, 2, 1, "x", "pd")) =
              "invalid input pd: x", "InvalidInput text");
      Assert (Display ((No_Value, 0, 1, "r")) = "no value: r",
              "NoValue text");
      Assert (Display ((Invalid_Input, 0, 0, "", "")) =
              "invalid input : ", "empty invalid input text");
      Assert (Display ((No_Value, 0, 0, "")) = "no value: ",
              "empty no value text");
      --  Given public constants, when read, then exact Rust values are kept.
      Assert (Max_Crossings = 64 and Max_Strands = 16 and Max_Letters = 64,
              "diagram and braid limits");
      Assert (Laurent_Terms = 128 and Poly2_V_Min = -32 and
              Poly2_V_Max = 31 and Poly2_Z_Min = -12 and Poly2_Z_Max = 19,
              "polynomial limits");
      Assert (Max_Alexander_Crossings = 20 and Max_Bracket_Crossings = 24 and
              Max_Homfly_Crossings = 20 and Max_Work_Letters = 4096,
              "function limits");
   end Check_Instance;

   procedure Check_Float (Test : in out Case_Type);
   procedure Check_Long_Float (Test : in out Case_Type);

   procedure Check_Float (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      procedure Check is new Check_Instance (Float);
   begin
      Check;
   end Check_Float;

   procedure Check_Long_Float (Test : in out Case_Type) is
      pragma Unreferenced (Test);
      procedure Check is new Check_Instance (Long_Float);
   begin
      Check;
   end Check_Long_Float;

   package Caller is new AUnit.Test_Caller (Case_Type);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Float contracts", Check_Float'Access));
      Result.Add_Test
        (Caller.Create ("Long_Float contracts", Check_Long_Float'Access));
      return Result;
   end Suite;
end Knots_Tests;

with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Knots with SPARK_Mode => On is
   subtype Real_Type is Real;
   Version                 : constant String := "0.1.1";
   Max_Crossings           : constant := 64;
   Max_Strands             : constant := 16;
   Max_Letters             : constant := 64;
   Laurent_Terms           : constant := 128;
   Poly2_V_Min             : constant := -32;
   Poly2_V_Max             : constant := 31;
   Poly2_Z_Min             : constant := -12;
   Poly2_Z_Max             : constant := 19;
   Max_Alexander_Crossings : constant := 20;
   Max_Bracket_Crossings   : constant := 24;
   Max_Homfly_Crossings    : constant := 20;
   Max_Work_Letters        : constant := 4096;

   type Status_Kind is (Success, Invalid_Input, No_Value);
   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Value;
   --  Length discriminants store caller text without a heap allocation.
   type Error
     (Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value =>
            null;
      end case;
   end record;

   function Display (Fault : Error) return String
   is (case Fault.Kind is
         when Invalid_Input =>
           "invalid input " & Fault.Name & ": " & Fault.Reason,
         when No_Value      => "no value: " & Fault.Reason)
      --  Reserve space for the prefix before concatenating caller text.
   with
     Pre =>
       (case Fault.Kind is
          when Invalid_Input =>
            Fault.Reason_Length <= Natural'Last - 16
            and then Fault.Name_Length
                     <= Natural'Last - 16 - Fault.Reason_Length,
          when No_Value      => Fault.Reason_Length <= Natural'Last - 10);

   generic
      type Value_Type is private;
      --  Indefinite results use the returned text lengths for storage.
   package Results is
      type Result
        (Has_Value     : Boolean;
         Kind          : Error_Kind;
         Name_Length   : Natural;
         Reason_Length : Natural)
      is record
         case Has_Value is
            when True =>
               Value : Value_Type;

            when False =>
               Fault : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      function Invalid (Name, Reason : String) return Result
      is (False,
          Invalid_Input,
          Name'Length,
          Reason'Length,
          (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
      function Unavailable (Reason : String) return Result
      is (False,
          No_Value,
          0,
          Reason'Length,
          (No_Value, 0, Reason'Length, Reason));
   end Results;

   subtype Edge_Label is Interfaces.Unsigned_8;
   type Roles is record
      Under_In  : Edge_Label := 0;
      Under_Out : Edge_Label := 0;
      Over_In   : Edge_Label := 0;
      Over_Out  : Edge_Label := 0;
      Positive  : Boolean := False;
   end record;

   type Pd_Code is private;
   type Braid_Word is private;
   type Laurent_Poly is private;
   type Poly2 is private;

private
   type Crossing is array (Natural range 0 .. 3) of Edge_Label;
   type Crossing_Array is
     array (Natural range 0 .. Max_Crossings - 1) of Crossing;
   type Component_Bits is array (Natural range 0 .. 127) of Boolean;
   type Pd_Code is record
      Crossings : Crossing_Array := [others => [others => 0]];
      Count     : Natural range 0 .. Max_Crossings := 0;
      Positive  : Interfaces.Unsigned_64 := 0;
      Starts    : Component_Bits := [others => False];
   end record;
   type Letter_Array is
     array (Natural range 0 .. Max_Letters - 1) of Interfaces.Integer_8;
   type Braid_Word is record
      Strands : Natural range 2 .. Max_Strands := 2;
      Length  : Natural range 0 .. Max_Letters := 0;
      Letters : Letter_Array := [others => 0];
   end record;
   type Coefficients is
     array (Natural range 0 .. Laurent_Terms - 1) of Interfaces.Integer_64;
   type Laurent_Poly is record
      Low    : Interfaces.Integer_32 := 0;
      Length : Natural range 0 .. Laurent_Terms := 0;
      Coeffs : Coefficients := [others => 0];
   end record;
   type Coefficients_2 is
     array (Integer range Poly2_V_Min .. Poly2_V_Max,
            Integer range Poly2_Z_Min .. Poly2_Z_Max)
     of Interfaces.Integer_64;
   type Poly2 is record
      Coeffs : Coefficients_2 := [others => [others => 0]];
   end record;
end Ricemath_Knots;

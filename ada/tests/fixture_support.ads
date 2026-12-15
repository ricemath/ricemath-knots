with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Support
  with SPARK_Mode => On
is
   use Ada.Strings.Unbounded;
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Fields : Strings.Vector;
      Line   : Positive;
   end record;
   package Rows is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Name    : Unbounded_String;
      Columns : Strings.Vector;
      Rows    : Fixture_Support.Rows.Vector;
   end record;
   Fixture_Error : exception;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Positive;
   function Field (Item : Row; Index : Positive) return String;
   type Integer_Value is range -(2**127) .. 2**127 - 1;
   package Integers is new Ada.Containers.Vectors (Positive, Integer_Value);
   function Exact (Text : String) return Integers.Vector;
   type Status_Kind is (Success, Invalid_Input, No_Value);
   type Outcome is record
      Status : Status_Kind := Success;
      Name   : Unbounded_String;
      Values : Integers.Vector;
   end record;
   subtype Report is Strings.Vector;
   procedure Finish (Result : Report);
   function Replay
     (Data     : Table;
      Name     : String;
      Evaluate : not null access function (Item : Row) return Outcome)
      return Report;
end Fixture_Support;

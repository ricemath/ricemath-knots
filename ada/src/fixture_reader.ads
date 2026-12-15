with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;

--  Reads the fixture files of tests/fixtures/ (tab separated).
--  The crate uses no float math, so every fixture row is an exact equality.
--  SPARK_Mode is Off: the unit uses file I/O and containers.

package Fixture_Reader
  with SPARK_Mode => Off
is
   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Row is Field_Vectors.Vector;
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, Row, Field_Vectors."=");

   --  An error is a value: Ok is False and Message names the line.
   type Table is record
      Ok      : Boolean := True;
      Message : Ada.Strings.Unbounded.Unbounded_String;
      Columns : Row;
      Rows    : Row_Vectors.Vector;
   end record;

   function Parse (Name, Text : String) return Table;
   --  Lines that start with '#' are skipped. The first other line holds the
   --  column names. A row with a wrong field count gives an error that names
   --  its line number.

   function Read_File (Path : String) return Table;

   function Column (T : Table; Name : String) return Natural;
   --  Index from 1, or 0 when the column does not exist.

   function Same_Exact (Got, Want : String) return Boolean;
   --  The replay rule of exact.tsv: equality of the text.
end Fixture_Reader;

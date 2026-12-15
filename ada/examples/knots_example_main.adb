with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Knots_Example;

procedure Knots_Example_Main is
   Output : Ada.Strings.Unbounded.Unbounded_String;
begin
   Knots_Example.Run (Output);
   Ada.Text_IO.Put (Ada.Strings.Unbounded.To_String (Output));
end Knots_Example_Main;

with AUnit.Test_Fixtures;

package Fixture_Tests
  with SPARK_Mode => On
is
   type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Reader (Test : in out Case_Type);
   procedure Check_Guards (Test : in out Case_Type);
   procedure Check_Replay (Test : in out Case_Type);
end Fixture_Tests;

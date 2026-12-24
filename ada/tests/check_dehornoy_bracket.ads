with AUnit.Test_Fixtures;

generic
   type Real is digits <>;
package Check_Dehornoy_Bracket is
   procedure Run (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class);
end Check_Dehornoy_Bracket;

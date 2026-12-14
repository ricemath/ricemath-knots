with AUnit.Run;
with AUnit.Reporter.Text;
with Knots_Tests;

procedure Run_Tests is
   procedure Run is new AUnit.Run.Test_Runner (Knots_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Run_Tests;

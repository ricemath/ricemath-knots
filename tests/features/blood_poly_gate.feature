Feature: Blood poly gate safeguards

  Scenario: Final replay and false tables
    Given the completed head
    When the Blood step replays the Rust table
    Then every public function of src/poly.rs matches Rust result text and each of the three false tables fails

  Scenario: Native test enforcement
    Given the completed head
    When blood test runs in the Blood step
    Then every new test runs and passes and a skipped or refused test fails the step

  Scenario: Native Blood enforcement
    Given the Blood sources, manifests and gate step
    When the foreign-linkage checks run
    Then no extern, ffi entry or C or Rust linkage is present

  Scenario: Blood gate scope
    Given tools/gate_scope.py and the Blood gate title
    When the gate_scope self-test runs
    Then it prints gate_scope self-test: ok

  Scenario: Missing Blood executable
    Given blood is absent from PATH
    When the Blood step runs
    Then it fails with a message naming blood

  Scenario: Offline integration checks
    Given the joined changelog and completed port
    When cargo test and the name, page and list checks run
    Then all pass

  Scenario: Final scope and guardrails
    Given the combined changes
    When the scope and owner guardrails are checked
    Then fixtures and user pages are unchanged and the Petri net is unchanged

  Scenario: Full review gate
    Given the completed head on a computer with Blood 0.0.25
    When the review runs tools/gate.sh
    Then it exits 0 and its last line is GATE GREEN

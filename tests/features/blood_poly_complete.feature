Feature: Blood port of src/poly.rs is complete

  Scenario: Remaining public declarations
    Given public declarations 12 through 23 of src/poly.rs
    When their Blood declarations and behavior are checked by blood/knots/poly_tests.blood
    Then names, argument order, defaults and error reasons match Rust

  Scenario: Numeric boundaries
    Given the wide arithmetic in blood/knots/wide.blood
    When blood/knots/wide_tests.blood and blood/knots/poly_tests.blood run
    Then carry, borrow, maximum-value and division cases pass

  Scenario: Complete native coverage
    Given all Blood test files
    When blood test runs
    Then no test fails, is skipped or is refused

  Scenario: Complete table coverage
    Given examples/blood_table.rs
    When it prints the table
    Then each ported function has at least three lines

  Scenario: Complete polynomial replay
    Given the Rust table
    When blood/check replays it
    Then every line matches and a missing or unknown function fails

  Scenario: Complete port guardrails
    Given the changed code
    When the native and workspace tests run
    Then they pass and the Petri net is unchanged

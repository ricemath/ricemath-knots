Feature: pyo3 package python/pyo3 with module pyrmathknots._native_pyo3
  Each scenario is proved by the test of the same name in python/tests/test_bdd_pyo3_package.py.

  Scenario: pyo3 package is excluded from the root workspace
    Given the root Cargo.toml
    When cargo metadata runs at the repo root
    Then python/pyo3 is not a workspace member and the root workspace builds unchanged

  Scenario: pyo3 package passes the root lints
    Given the package python/pyo3
    When cargo clippy runs for python/pyo3 with -D warnings
    Then it exits 0 with the root lint tables applied

  Scenario: compiled module imports
    Given the module built in develop mode
    When import pyrmathknots._native_pyo3 runs
    Then the import succeeds and the module reports abi3 for Python 3.11 or later

  Scenario: exception classes match the ctypes layer
    Given python/pyrmathknots/_errors.py and the pyo3 module
    When each exception class is compared
    Then the name, the base classes, the fields and the status number are equal

  Scenario: Rust errors map to the ctypes classes
    Given each C status that the ctypes layer maps to an exception
    When the Rust error for that status is raised through the pyo3 module
    Then the Python class is the same class that the ctypes layer raises

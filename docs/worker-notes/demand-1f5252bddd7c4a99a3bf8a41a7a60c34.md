Plan: R package in r/ (DESCRIPTION, NAMESPACE, R/, src/ with .Call wrappers to capi, tests/testthat, man/).
Tests replay tests/fixtures/exact.tsv; errors tested via condition classes. Gate step builds capi, installs r/ to a temp lib, runs testthat.
Then r/README.md, check_pages.py and pages edits.

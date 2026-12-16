KNOTS-REFACTORY-12-PAGES-TEST: fix govet shadow of err in go/pages_test.go

Fix: the os.WriteFile call in runGo now assigns to the outer `err` (`=`, not `:=`). Behaviour unchanged.
Checks passed: gofmt, go vet, golangci-lint (in go/), go test, cargo clippy, check_lints.py.
No baseline entry exists for go/pages_test.go, so no count changed.
tools/gate.sh was not run: the call needed approval, and it was not retried.

Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>

Plan: fix govet shadow at go/pages_test.go:37 by assigning to the outer `err` (`=` not `:=`); behaviour unchanged.
Then check baseline.txt for a go entry, run gofmt, go vet, golangci-lint, go test and tools/gate.sh.

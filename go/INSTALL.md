# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install with go get

```sh
go get ricemath.com/knots@latest
```

To fix a version, use `go get ricemath.com/knots@v0.1.1`.

Import the package:

```go
import "ricemath.com/knots"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/knots"
)

func main() {
	pd := knots.PdCodeUnknot()
	fmt.Println(knots.ComponentCount(&pd))
}
```

The program prints `1`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads that form from 1.25.

## Offline builds

Run `go mod vendor` in your application. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots/go
go test ./...
```

The tests that read the repository run only in a clone.

## For maintainers

The folder cgo holds a second package, `ricemath.com/knots/cgo`. It needs a C compiler and the C library of this repository. Its files use the build tag `ricemath_capi`.

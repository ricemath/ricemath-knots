import re, subprocess, sys, pathlib, os, tempfile
ROOT = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(ROOT / "tools")); sys.path.insert(0, str(ROOT / ".scratch"))
sys.argv = [sys.argv[0], str(ROOT)]
import check_pages as cp
import gen
fm = (ROOT / "docs/pages/functions.md").read_text()
desc = fm.split("## In plain words\n", 1)[1].split("\n## Words to know", 1)[0].strip()
words = fm.split("## Words to know\n", 1)[1].split("\n## Facts about a diagram", 1)[0].strip()
GH = cp.B
TAIL = cp.FOOTER + "\n\n" + cp.MARK + "\n"
def index(lang):
    rows = ["| Function | Details | Use |", "|---|---|---|"]
    for f in gen.ORDER:
        name = gen.camel(f) if lang == 0 else f
        sig = name if lang == 0 else f"{f}(" + ", ".join(r[0] for r in gen.IN[f]) + ")"
        rows.append(f"| `{sig}` | [Details](#{name.lower().replace('_', '')}) | {gen.F[f]['plain'].split('. ')[0].rstrip('.')}. |")
    return "\n".join(rows)
def anchor_fix(t):
    return t
def run_full_go(src):
    d = pathlib.Path(tempfile.mkdtemp(dir=ROOT / ".scratch"))
    (d / "go.mod").write_text(f"module ex\n\ngo 1.24\n\nrequire ricemath.com/knots v0.0.0\n\nreplace ricemath.com/knots => {ROOT / 'go'}\n")
    (d / "main.go").write_text(src)
    env = dict(os.environ, GOFLAGS="-mod=mod", GOPROXY="off", GOWORK="off", GOTOOLCHAIN="local", CGO_ENABLED="0")
    r = subprocess.run(["go", "run", "."], cwd=d, env=env, capture_output=True, text=True)
    if r.returncode: print(r.stderr); sys.exit(1)
    return r.stdout.rstrip("\n")
GO_ERR = '''package main

import (
	"errors"
	"fmt"

	knots "ricemath.com/knots"
)

func main() {
	// A braid with one crossing has one loop, so loop number 1 does not exist.
	w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
	if err != nil {
		panic(err)
	}
	pd, err := knots.BraidClosure(&w)
	if err != nil {
		panic(err)
	}
	_, err = knots.LinkingNumber(&pd, 0, 1)
	fmt.Printf("invalid input: %t\\n", errors.Is(err, knots.ErrInvalidInput))
	var detail *knots.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\\nreason: %s\\nerror: %s\\n", detail.Name, detail.Reason, detail)
	}
}'''
GO_OK = (ROOT / "go/README.md").read_text().split("```go\n", 1)[1].split("```\n", 1)[0].rstrip("\n")
PL_ERR = '''use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure linking_number);

my $word = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd   = braid_closure($word);
my $ok   = eval { linking_number( $pd, 0, 1 ); 1 };
my $error = $@;
if ( !$ok ) {
    die $error if !ref($error) || !$error->isa('Math::RiceMath::Knots::Error::InvalidInput');
    print 'kind: ', $error->kind, "\\n";
    print 'name: ', $error->name, "\\n";
    print 'reason: ', $error->reason, "\\n";
    print 'message: ', $error->message, "\\n";
}'''
def run_full_perl(src):
    r = subprocess.run(["perl", "-I", str(ROOT / "perl/lib"), "-e", src], capture_output=True, text=True)
    if r.returncode: print(r.stderr); sys.exit(1)
    return r.stdout.rstrip("\n")
def clean(s): return "\n".join(l.rstrip() for l in s.split("\n"))
def go_page():
    body, outs = gen.build(0)
    ok_out = run_full_go(GO_OK) if False else None
    err_out = run_full_go(GO_ERR)
    old = (ROOT / "go/README.md").read_text()
    first_out = old.split("```text\n", 1)[1].split("```\n", 1)[0].rstrip("\n")
    p = f"""# knots (ricemath-knots), for Go

{cp.LANGUAGES}

{desc}

This page is for the Go package `ricemath.com/knots` (package name `knots`). It uses only the Go standard library. Each result is exact. No result is a floating-point number.

{words}

## Install

The Go package is not released yet, so `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots/go
go build ./...
```

To use the package in your own module, add these two lines to your `go.mod`. Replace the path with the path of your checkout:

```text
require ricemath.com/knots v0.0.0
replace ricemath.com/knots => /path/to/ricemath-knots/go
```

- **Go version:** Go 1.24 or later.
- **Dependencies:** none. The package needs no cgo and no other module.
- **Platforms:** The tests run on Linux (amd64). The package also builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- **Import line:** `import knots "ricemath.com/knots"`

## Quick start

This program gets a result. It builds the closure of a braid with three crossings (a trefoil knot) and prints its Alexander polynomial. Run it from your module with `go run .`.

```go
{GO_OK}
```

```text
{first_out}
```

This program shows an error. It asks for the linking number of loop 0 and loop 1, but the diagram has only one loop.

```go
{GO_ERR}
```

```text
{err_out}
```

## Functions

Each function has its own section. The table is the index.

{index(0)}

Build the inputs with these functions. A `PdCode` is a checked list of crossings. A `BraidWord` is a checked list of signed letters.

- `NewPdCode(crossings [][4]uint8) (PdCode, error)`: build a `PdCode` from a list of crossings. Each crossing has four edge labels.
- `PdCodeFromOriented(roles []Roles) (PdCode, error)`: build a `PdCode` from the roles of each crossing.
- `PdCodeUnknot() PdCode`: the diagram of one circle with no crossing.
- `NewBraidWord(strands int, letters []int8) (BraidWord, error)`: build a `BraidWord` from 2 to 16 strands and 0 to 64 signed letters.

{body}
## Errors

A function that can fail returns a value and an error. Test the error with `errors.Is` and one of these two values:

- `knots.ErrInvalidInput`: you gave an input that breaks a rule. Correct the input.
- `knots.ErrNoValue`: the input is valid, but the exact result does not fit the checked limits. Use a smaller input.

To read the fields, use `errors.As` with `*knots.InvalidInputError` (fields `Name` and `Reason`) or `*knots.NoValueError` (field `Reason`). The error text is `invalid input {{name}}: {{reason}}` or `no value: {{reason}}`. The second quick start program shows both tests.

## Number types

- A count is an `int`. A sum of signs is an `int32`. A determinant is a `uint64`. An Arf invariant is a `uint8`.
- A count of colourings is a `*big.Int`. It is checked to fit 128 bits.
- A `LaurentPoly` holds at most 128 `int64` coefficients, with `int32` exponents. A zero polynomial has no exponent range.
- A `Poly2` holds `int64` coefficients for `v` from -32 to 31 and `z` from -12 to 19.
- PD labels are `uint8`. Braid letters are `int8`. A loop number or crossing number counts from 0.
- A result that does not fit gives `ErrNoValue`. The package never rounds.

## Accuracy

Every result is an exact whole number or an exact polynomial with whole coefficients. The package uses no floating-point numbers, so the largest error is 0. The tests compare the results of each function with exact tables made by separate Python programs. They compare whole numbers with `==`. Some calculations take a long time: the Kauffman bracket and the HOMFLY-PT polynomial have a cost that grows exponentially with the crossing count.

## Release notes

Newest first. The full list is in [CHANGELOG.md]({GH}CHANGELOG.md). The list for this package is in [go/CHANGELOG.md]({GH}go/CHANGELOG.md).

- **0.1.1:** The first Go version. It has the 31 functions of the Rust crate, and the types `PdCode`, `Roles`, `BraidWord`, `LaurentPoly` and `Poly2`. It is not released: the form of a release will be the git tag `go/v0.1.1`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

- The package `ricemath.com/knots/cgo` (imported as `knotscgo`) calls the Rust library through the C library. It needs a C compiler and a build of `ricemath-knots-capi`. See [docs/go.md]({GH}docs/go.md).
- The Go checks run with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off`. The gate runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck`, `golangci-lint` and the tests with the race detector. Run it from the repository root with `tools/gate.sh`.
- The tests replay the rows of the generated tables and compare exact results and errors. The examples on this page run in `go/pages_test.go`, which compares the printed output with the text block after each example.
- A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise.

{TAIL}"""
    return p
def perl_page():
    body, outs = gen.build(1)
    old = (ROOT / "docs/perl.md").read_text()
    objs = old.split("### Input and result objects\n", 1)[1].split("\n## Errors", 1)[0].strip()
    tech = old.split("## Lint and tests\n", 1)[1].split("\n## Example", 1)[0].strip()
    ex = old.split("## Example\n", 1)[1].strip()
    err_out = run_full_perl(PL_ERR)
    table = old.split("| Function and arguments | Result and limits |\n|---|---|\n", 1)[1].split("\n\n", 1)[0]
    p = f"""# Math::RiceMath::Knots, for Perl

{cp.LANGUAGES}

{desc}

This page is for the Perl module `Math::RiceMath::Knots`, version 0.1.1. It is written in pure Perl. It needs no compiler and no Rust library. Each result is exact.

{words}

## Install

The module is in this repository only. It is not in CPAN. Build from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots
perl -I perl/lib perl/examples/example.pl
```

For your own script, point Perl at the module folder of the checkout:

```sh
PERL5LIB="$PWD/perl/lib" perl your_script.pl
```

- **Perl version:** Perl 5.20 or later.
- **Dependencies:** Perl core modules only. The tests also need `Test2::V0`.
- **Platforms:** Any platform that runs Perl 5.20. The tests run on Linux.
- **Import line:** `use Math::RiceMath::Knots qw(writhe BraidWord braid_closure);` Nothing is exported by default. List the names that you need.

## Quick start

This script gets results. It builds the closure of a braid with three crossings (a trefoil knot), then prints its Jones polynomial, determinant, Fox colouring count and alternation. At the end it shows an error.

{ex}

This script shows an error alone. It asks for the linking number of loop 0 and loop 1, but the diagram has only one loop.

```perl
{PL_ERR}
```

```text
{err_out}
```

## Functions

Each function has its own section. All arguments are positional. `pd` is a `PdCode` object. `a`, `b` are `BraidWord` objects. The table is the index.

| Function and arguments | Details | Use |
|---|---|---|
""" + "\n".join(f"| `{f}(" + ", ".join(r[0] for r in gen.IN[f]) + f")` | [Details](#{f}) | {gen.F[f]['plain'].split('. ')[0].rstrip('.')}. |" for f in gen.ORDER) + f"""
| `BraidWord()` | [Objects](#input-and-result-objects) | Class name of braid words |
| `PdCode()` | [Objects](#input-and-result-objects) | Class name of PD codes |
| `Roles()` | [Objects](#input-and-result-objects) | Class name of crossing roles |
| `LaurentPoly()` | [Objects](#input-and-result-objects) | Class name of Laurent polynomials |
| `Poly2()` | [Objects](#input-and-result-objects) | Class name of polynomials in two variables |

{body}
## Input and result objects

{objs}

## Errors

Calls throw objects derived from `Math::RiceMath::Knots::Error`. Capture `$@` at once after `eval`. Use `ref` and `->isa` before you read it. The second quick start script shows the pattern.

- `Math::RiceMath::Knots::Error::InvalidInput`: you gave an input that breaks a rule. Methods: `kind` (the text `InvalidInput`), `name` (the argument name), `reason` and `message`. Correct the input.
- `Math::RiceMath::Knots::Error::NoValue`: the input is valid, but the exact result does not fit the checked limits. Methods: `kind` (the text `NoValue`), `reason` and `message`. `name` is undefined. Use a smaller input.

Both classes become their message in a string. A calculation can fail on an intermediate number even when the final result would fit. A Perl type error (for example a wrong object type) is not always an error object. Pass the documented types.

## Number types

- A count, a sum of signs and a loop number are Perl integers. Loop numbers and crossing numbers count from 0.
- A truth value is a normal Perl truth value. Test it for truth. Do not compare it with a text.
- A determinant is a string of decimal digits. A count of colourings above 2^31 is a `Math::BigInt` object. Do not turn it into a floating-point number.
- A `LaurentPoly` holds at most 128 coefficients, with signed 32-bit exponents and signed 64-bit coefficients.
- A `Poly2` holds `v` from -32 to 31 and `z` from -12 to 19.

## Accuracy

Every result is an exact whole number or an exact polynomial with whole coefficients. The module uses no floating-point numbers, so the largest error is 0. The tests compare the results of each function with exact tables made by separate Python programs. Some calculations take a long time: the Kauffman bracket and the HOMFLY-PT polynomial have a cost that grows exponentially with the crossing count.

## Release notes

Newest first. The full list is in [CHANGELOG.md]({GH}CHANGELOG.md).

- **0.1.1:** The first Perl version. It has the 31 functions of the Rust crate and the classes `BraidWord`, `PdCode`, `Roles`, `LaurentPoly` and `Poly2`. It is in this repository only, not in CPAN.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

The module is a pure-Perl port. It follows the same exact integer rules as the Rust crate. The [C interface]({GH}docs/c-api.md) and the [Python binding]({GH}docs/python.md) are separate ways to use the Rust code.

{tech}

`perl/t/20-docs.t` also runs each Perl example block of this page and compares its output with the text block after it.

{TAIL}"""
    return p
if __name__ == "__main__":
    (ROOT / "go/README.md").write_text(go_page())
    (ROOT / "docs/perl.md").write_text(perl_page())

package knots_test

import (
	"errors"
	"fmt"

	knots "github.com/ricemath/ricemath-knots-rust/go"
)

// docs:start
func ExampleAlexanderPolynomial() {
	// First successful alexander_polynomial row in exact.tsv: unknot.
	pd := knots.PdCodeUnknot()
	poly, err := knots.AlexanderPolynomial(&pd)
	if err != nil {
		panic(err)
	}
	low, _ := poly.LowExponent()
	fmt.Printf("Alexander (t): low=%d coeffs=%v\n", low, poly.Coefficients())
	// Output:
	// Alexander (t): low=0 coeffs=[1]
}

// docs:end

func ExampleFoxColoringCount() {
	// First successful fox_coloring_count row in exact.tsv: unknot, p=2.
	pd := knots.PdCodeUnknot()
	count, err := knots.FoxColoringCount(&pd, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Fox p=2: %s\n", count.String())
	// Output:
	// Fox p=2: 2
}

func ExampleHandleReduce() {
	// First successful handle_reduce row in exact.tsv: empty3.
	word, err := knots.NewBraidWord(3, nil)
	if err != nil {
		panic(err)
	}
	reduced, err := knots.HandleReduce(&word)
	if err != nil {
		panic(err)
	}
	fmt.Printf("reduced: strands=%d letters=%v\n", reduced.Strands(), reduced.Letters())
	// Output:
	// reduced: strands=3 letters=[]
}

func ExampleHomflyPolynomial() {
	// First successful homfly_polynomial row in exact.tsv: unknot.
	pd := knots.PdCodeUnknot()
	poly, err := knots.HomflyPolynomial(&pd)
	if err != nil {
		panic(err)
	}
	vLow, vHigh, _ := poly.VRange()
	zLow, zHigh, _ := poly.ZRange()
	fmt.Printf("HOMFLY-PT (v,z): v=%d..%d z=%d..%d coefficient(0,0)=%d\n",
		vLow, vHigh, zLow, zHigh, poly.Coefficient(0, 0))
	// Output:
	// HOMFLY-PT (v,z): v=0..0 z=0..0 coefficient(0,0)=1
}

// docs:start
func Example_errors() {
	// First linking_number error row in exact.tsv: t2_2, i=0, j=0.
	pd, err := knots.NewPdCode([][4]uint8{{3, 2, 4, 1}, {2, 3, 1, 4}})
	if err != nil {
		panic(err)
	}
	_, err = knots.LinkingNumber(&pd, 0, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, knots.ErrInvalidInput))
	var detail *knots.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\nerror: %s\n", detail.Name, detail.Reason, detail)
	}
	// Output:
	// invalid input: true
	// argument: j
	// reason: must be below the component count and differ from i
	// error: invalid input j: must be below the component count and differ from i
}

// docs:end

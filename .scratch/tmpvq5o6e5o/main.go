package main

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
	fmt.Printf("invalid input: %t\n", errors.Is(err, knots.ErrInvalidInput))
	var detail *knots.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\nerror: %s\n", detail.Name, detail.Reason, detail)
	}
}
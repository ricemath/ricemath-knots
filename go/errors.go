package knots

import "errors"

// ErrInvalidInput identifies errors caused by an invalid argument.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies errors caused by a result that cannot be represented.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes an invalid argument, matching Rust Error::InvalidInput.
type InvalidInputError struct {
	Name, Reason string
}

func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes an unrepresentable result, matching Rust Error::NoValue.
type NoValueError struct {
	Reason string
}

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

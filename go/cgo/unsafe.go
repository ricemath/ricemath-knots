//go:build cgo

package knotscgo

import "unsafe"

// ptr is the untyped pointer that the C calls take.
type ptr = unsafe.Pointer

// addr returns p as an untyped pointer.
func addr[S any](p *S) ptr { return ptr(p) }

// reinterpret views the memory at p as a T.
func reinterpret[T, S any](p *S) *T { return (*T)(ptr(p)) }

// view returns n elements of type T that start at p.
func view[T, S any](p *S, n int) []T { return unsafe.Slice(reinterpret[T](p), n) }

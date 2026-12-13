package main

import (
	"errors"
	"fmt"

	knots "ricemath.com/knots"
)

var _ = errors.New

func ex0() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.ComponentCount(&pd))
}

func ex1() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.Writhe(&pd))
}

func ex2() {
w, err := knots.NewBraidWord(2, []int8{1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.LinkingNumber(&pd, 0, 1)
if err != nil {
	panic(err)
}
fmt.Println(n)
}

func ex3() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.SeifertCircleCount(&pd))
}

func ex4() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(pd.CrossingCount(), pd.ComponentCount())
}

func ex5() {
w, err := knots.NewBraidWord(3, []int8{1, -2, 1})
if err != nil {
	panic(err)
}
fmt.Println(knots.ExponentSum(&w))
}

func ex6() {
w, err := knots.NewBraidWord(2, []int8{1, -1, 1})
if err != nil {
	panic(err)
}
r, err := knots.HandleReduce(&w)
if err != nil {
	panic(err)
}
fmt.Println(r.Letters())
}

func ex7() {
w, err := knots.NewBraidWord(2, []int8{1, -1})
if err != nil {
	panic(err)
}
ok, err := knots.IsTrivialBraid(&w)
if err != nil {
	panic(err)
}
fmt.Println(ok)
}

func ex8() {
w, err := knots.NewBraidWord(2, []int8{1, 1, -1})
if err != nil {
	panic(err)
}
v, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
ok, err := knots.BraidsEqual(&w, &v)
if err != nil {
	panic(err)
}
fmt.Println(ok)
}

func ex9() {
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
v, err := knots.NewBraidWord(2, []int8{1, 1})
if err != nil {
	panic(err)
}
order, err := knots.SigmaCompare(&w, &v)
if err != nil {
	panic(err)
}
fmt.Println(order)
}

func ex10() {
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
out := make([]knots.LaurentPoly, 4)
n, err := knots.BurauMatrix(&w, out)
if err != nil {
	panic(err)
}
fmt.Println(n)
for _, p := range out {
	low, _ := p.LowExponent()
	fmt.Println(low, p.Coefficients())
}
}

func ex11() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.AlexanderPolynomial(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
}

func ex12() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.ConwayPolynomial(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
}

func ex13() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
d, err := knots.KnotDeterminant(&pd)
if err != nil {
	panic(err)
}
fmt.Println(d)
}

func ex14() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
a, err := knots.ArfInvariant(&pd)
if err != nil {
	panic(err)
}
fmt.Println(a)
}

func ex15() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.KauffmanBracket(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
}

func ex16() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.JonesPolynomial(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
}

func ex17() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.HomflyPolynomial(&pd)
if err != nil {
	panic(err)
}
fmt.Println(p.VRange())
fmt.Println(p.ZRange())
fmt.Println(p.Coefficient(2, 0), p.Coefficient(4, 0))
}

func ex18() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.BraidIndexLowerBound(&pd)
if err != nil {
	panic(err)
}
fmt.Println(n)
}

func ex19() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsAlternating(&pd))
}

func ex20() {
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.KinkCount(&pd))
}

func ex21() {
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
r, circles, err := knots.RemoveKinks(&pd)
if err != nil {
	panic(err)
}
fmt.Println(r.CrossingCount(), circles)
}

func ex22() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
m := knots.Mirror(&pd)
fmt.Println(knots.Writhe(&pd), knots.Writhe(&m))
}

func ex23() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsPlusAdequate(&pd))
}

func ex24() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsMinusAdequate(&pd))
}

func ex25() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.AllAStateCircles(&pd))
}

func ex26() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.AllBStateCircles(&pd))
}

func ex27() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.FoxColoringCount(&pd, 3)
if err != nil {
	panic(err)
}
fmt.Println(n)
}

func ex28() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.FoxColoringCountMod(&pd, 6)
if err != nil {
	panic(err)
}
fmt.Println(n)
}

func ex29() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
ok, err := knots.IsFoxColorable(&pd, 5)
if err != nil {
	panic(err)
}
fmt.Println(ok)
}

func ex30() {
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsTricolorable(&pd))
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
}

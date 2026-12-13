import re, subprocess, sys, pathlib, tempfile, os
ROOT = pathlib.Path(sys.argv[1])
fm = (ROOT / "docs/pages/functions.md").read_text()
parts = re.split(r"^### (.+)$", fm, flags=re.M)
F = {}
for i in range(1, len(parts) - 1, 2):
    b = parts[i + 1]
    def g(k, b=b):
        m = re.search(r"^\*\*%s:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)" % k, b, re.M | re.S)
        return m.group(1).strip() if m else ""
    F[parts[i].strip()] = dict(plain=" ".join(g("In plain words").split()), method=g("Method"), result=g("Result"))
ORDER = ["component_count", "writhe", "linking_number", "seifert_circle_count", "braid_closure", "exponent_sum", "handle_reduce", "is_trivial_braid", "braids_equal", "sigma_compare", "burau_matrix", "alexander_polynomial", "conway_polynomial", "knot_determinant", "arf_invariant", "kauffman_bracket", "jones_polynomial", "homfly_polynomial", "braid_index_lower_bound", "is_alternating", "kink_count", "remove_kinks", "mirror", "is_plus_adequate", "is_minus_adequate", "all_a_state_circles", "all_b_state_circles", "fox_coloring_count", "fox_coloring_count_mod", "is_fox_colorable", "is_tricolorable"]
def camel(n): return "".join(x.capitalize() for x in n.split("_"))
def pdrow(lim="0 to 64 crossings"): return ("pd", "PD", "The diagram, as a PD code (a checked list of crossings).", lim)
TY = {"PD": ("`*PdCode`", "`PdCode` object"), "BR": ("`*BraidWord`", "`BraidWord` object"),
      "INT": ("`int`", "integer"), "U32": ("`uint32`", "integer"), "OUT": ("`[]LaurentPoly`", "array reference")}
KNOT = "0 to 20 crossings; one loop only"
def B(m="The braid word.", l="2 to 16 strands, 0 to 64 letters"): return ("b", "BR", m, l)
IN = {}
for f in "component_count writhe seifert_circle_count is_alternating kink_count remove_kinks mirror is_plus_adequate is_minus_adequate all_a_state_circles all_b_state_circles is_tricolorable".split():
    IN[f] = [pdrow()]
for f in "exponent_sum handle_reduce is_trivial_braid".split():
    IN[f] = [B()]
for f in "alexander_polynomial conway_polynomial knot_determinant arf_invariant".split():
    IN[f] = [pdrow(KNOT)]
IN.update({
 "linking_number": [pdrow(), ("i", "INT", "Number of the first loop.", "0 up to the loop count minus 1; not equal to `j`"), ("j", "INT", "Number of the second loop.", "0 up to the loop count minus 1; not equal to `i`")],
 "braid_closure": [B(l="2 to 16 strands, 0 to 64 letters; each strand must take part in a letter")],
 "braids_equal": [("a", "BR", "The first braid word.", "2 to 16 strands, 0 to 64 letters"), ("b", "BR", "The second braid word.", "same strand count as `a`")],
 "sigma_compare": [("a", "BR", "The first braid word.", "2 to 16 strands, 0 to 64 letters"), ("b", "BR", "The second braid word.", "same strand count as `a`")],
 "burau_matrix": [B(), ("out", "OUT", "The table that the function fills, row by row.", "at least strands times strands entries")],
 "kauffman_bracket": [pdrow("0 to 24 crossings; a link is allowed")], "jones_polynomial": [pdrow("0 to 24 crossings; a link is allowed")],
 "homfly_polynomial": [pdrow("0 to 20 crossings; a link is allowed")], "braid_index_lower_bound": [pdrow("0 to 20 crossings")],
 "fox_coloring_count": [pdrow(), ("p", "U32", "The number of colours.", "a prime from 2 to 65535")],
 "fox_coloring_count_mod": [pdrow(), ("n", "U32", "The number of colours.", "a whole number from 2 to 65535")],
 "is_fox_colorable": [pdrow(), ("n", "U32", "The number of colours.", "a whole number from 2 to 65535")],
})
RES = {
 "component_count": ("`int`", "integer"), "writhe": ("`int32`", "integer"), "linking_number": ("`int32`", "integer"), "seifert_circle_count": ("`int`", "integer"),
 "braid_closure": ("`PdCode`", "`PdCode` object"), "exponent_sum": ("`int32`", "integer"), "handle_reduce": ("`BraidWord`", "`BraidWord` object"),
 "is_trivial_braid": ("`bool`", "Perl truth value"), "braids_equal": ("`bool`", "Perl truth value"), "sigma_compare": ("`int`: -1, 0 or 1", "integer: -1, 0 or 1"),
 "burau_matrix": ("`int`", "integer"), "alexander_polynomial": ("`LaurentPoly`", "`LaurentPoly` object"), "conway_polynomial": ("`LaurentPoly`", "`LaurentPoly` object"),
 "knot_determinant": ("`uint64`", "string of decimal digits"), "arf_invariant": ("`uint8`: 0 or 1", "integer: 0 or 1"),
 "kauffman_bracket": ("`LaurentPoly`", "`LaurentPoly` object"), "jones_polynomial": ("`LaurentPoly`", "`LaurentPoly` object"),
 "homfly_polynomial": ("`Poly2`", "`Poly2` object"), "braid_index_lower_bound": ("`int`", "integer"), "is_alternating": ("`bool`", "Perl truth value"),
 "kink_count": ("`int`", "integer"), "remove_kinks": ("`PdCode` and `int`", "list of a `PdCode` object and an integer"), "mirror": ("`PdCode`", "`PdCode` object"),
 "is_plus_adequate": ("`bool`", "Perl truth value"), "is_minus_adequate": ("`bool`", "Perl truth value"), "all_a_state_circles": ("`int`", "integer"), "all_b_state_circles": ("`int`", "integer"),
 "fox_coloring_count": ("`*big.Int`", "integer, or `Math::BigInt` above 2^31"), "fox_coloring_count_mod": ("`*big.Int`", "integer, or `Math::BigInt` above 2^31"),
 "is_fox_colorable": ("`bool`", "Perl truth value"), "is_tricolorable": ("`bool`", "Perl truth value"),
}
GOCALL = {
 "component_count": "func ComponentCount(pd *PdCode) int", "writhe": "func Writhe(pd *PdCode) int32", "linking_number": "func LinkingNumber(pd *PdCode, i, j int) (int32, error)",
 "seifert_circle_count": "func SeifertCircleCount(pd *PdCode) int", "braid_closure": "func BraidClosure(b *BraidWord) (PdCode, error)", "exponent_sum": "func ExponentSum(b *BraidWord) int32",
 "handle_reduce": "func HandleReduce(b *BraidWord) (result BraidWord, err error)", "is_trivial_braid": "func IsTrivialBraid(b *BraidWord) (bool, error)",
 "braids_equal": "func BraidsEqual(a, b *BraidWord) (bool, error)", "sigma_compare": "func SigmaCompare(a, b *BraidWord) (order int, err error)",
 "burau_matrix": "func BurauMatrix(b *BraidWord, out []LaurentPoly) (result int, err error)", "alexander_polynomial": "func AlexanderPolynomial(pd *PdCode) (p LaurentPoly, err error)",
 "conway_polynomial": "func ConwayPolynomial(pd *PdCode) (p LaurentPoly, err error)", "knot_determinant": "func KnotDeterminant(pd *PdCode) (v uint64, err error)",
 "arf_invariant": "func ArfInvariant(pd *PdCode) (uint8, error)", "kauffman_bracket": "func KauffmanBracket(pd *PdCode) (p LaurentPoly, err error)",
 "jones_polynomial": "func JonesPolynomial(pd *PdCode) (p LaurentPoly, err error)", "homfly_polynomial": "func HomflyPolynomial(pd *PdCode) (p Poly2, err error)",
 "braid_index_lower_bound": "func BraidIndexLowerBound(pd *PdCode) (int, error)", "is_alternating": "func IsAlternating(pd *PdCode) bool", "kink_count": "func KinkCount(pd *PdCode) int",
 "remove_kinks": "func RemoveKinks(pd *PdCode) (PdCode, int, error)", "mirror": "func Mirror(pd *PdCode) PdCode", "is_plus_adequate": "func IsPlusAdequate(pd *PdCode) bool",
 "is_minus_adequate": "func IsMinusAdequate(pd *PdCode) bool", "all_a_state_circles": "func AllAStateCircles(pd *PdCode) int", "all_b_state_circles": "func AllBStateCircles(pd *PdCode) int",
 "fox_coloring_count": "func FoxColoringCount(pd *PdCode, p uint32) (*big.Int, error)", "fox_coloring_count_mod": "func FoxColoringCountMod(pd *PdCode, n uint32) (*big.Int, error)",
 "is_fox_colorable": "func IsFoxColorable(pd *PdCode, n uint32) (bool, error)", "is_tricolorable": "func IsTricolorable(pd *PdCode) bool",
}
PERLCALL = {"remove_kinks": "my ( $pd2, $extra_circles ) = remove_kinks($pd);", "burau_matrix": "my @out = (undef) x 4;\nmy $count = burau_matrix( $b, \\@out );"}
def perlcall(f):
    if f in PERLCALL: return PERLCALL[f]
    args = ", ".join("$" + r[0] for r in IN[f])
    return f"my $result = {f}({args});"
IV, NV = "InvalidInput", "NoValue"
LINK = (IV, "The diagram is a link (more than one loop).", "Give a diagram of a knot, with one loop.")
def lim(n): return (IV, f"The diagram has more than {n} crossings.", f"Give a diagram with at most {n} crossings.")
BIG = (NV, "A number is too large for its type, or the result has too many terms.", "Use a smaller diagram. The exact result cannot be stored.")
SMALL = (NV, "A number is too large for its type.", "Use a smaller diagram.")
W4096 = "Use a shorter braid word."
STR = (IV, "The two words have different strand counts.", "Give two words with the same strand count.")
ERR = {
 "linking_number": [(IV, "`i` or `j` is not below the loop count, or `j` equals `i`.", "Give two different loop numbers, counted from 0, below the loop count.")],
 "braid_closure": [(IV, "A strand takes part in no letter.", "Use a braid word in which each strand has a letter next to it.")],
 "handle_reduce": [(NV, "The work needs more than 4096 letters, or the result has more than 64 letters.", W4096)],
 "is_trivial_braid": [(NV, "The work needs more than 4096 letters.", W4096)],
 "braids_equal": [STR, (NV, "The work needs more than 4096 letters.", W4096)],
 "sigma_compare": [STR, (NV, "The work needs more than 4096 letters.", W4096)],
 "burau_matrix": [(IV, "`out` has fewer than strands times strands entries.", "Give a longer `out`."), (NV, "A coefficient or a polynomial is too large for its type.", "Use a shorter braid word. `out` can be partly written.")],
 "alexander_polynomial": [LINK, lim(20), SMALL], "conway_polynomial": [LINK, lim(20), BIG], "knot_determinant": [LINK, lim(20), SMALL], "arf_invariant": [LINK, lim(20), SMALL],
 "kauffman_bracket": [lim(24), BIG], "jones_polynomial": [lim(24), BIG],
 "homfly_polynomial": [lim(20), (NV, "A coefficient is too large, or a power is outside the range of `v` (-32 to 31) or `z` (-12 to 19).", "Use a smaller diagram.")],
 "braid_index_lower_bound": [lim(20), (NV, "The HOMFLY-PT polynomial does not fit its type.", "Use a smaller diagram.")],
 "remove_kinks": [("error", "A smoothing in the work does not give a valid diagram.", "Check the diagram. Read the error text to find the cause.")],
 "fox_coloring_count": [(IV, "`p` is not a prime below 65536.", "Give a prime from 2 to 65535."), (NV, "The count does not fit 128 bits.", "Use a smaller diagram.")],
 "fox_coloring_count_mod": [(IV, "`n` is outside the range 2 to 65535.", "Give `n` from 2 to 65535."), (NV, "The count does not fit 128 bits.", "Use a smaller diagram.")],
 "is_fox_colorable": [(IV, "`n` is outside the range 2 to 65535.", "Give `n` from 2 to 65535.")],
}
CHK = "if err != nil {\n\tpanic(err)\n}\n"
def go_w(s, l, n="w"): return f"{n}, err := knots.NewBraidWord({s}, []int8{{{l}}})\n" + CHK
def go_pd(s, l): return go_w(s, l) + "pd, err := knots.BraidClosure(&w)\n" + CHK
GT = go_pd(2, "1, 1, 1")
def gpoly(call): return f"p, err := knots.{call}(&pd)\n" + CHK + "low, _ := p.LowExponent()\nfmt.Println(low, p.Coefficients())\n"
def gone(call, var="n"): return f"{var}, err := knots.{call}\n" + CHK + f"fmt.Println({var})\n"
GOEX = {
 "component_count": GT + "fmt.Println(knots.ComponentCount(&pd))\n",
 "writhe": GT + "fmt.Println(knots.Writhe(&pd))\n",
 "linking_number": go_pd(2, "1, 1") + gone("LinkingNumber(&pd, 0, 1)"),
 "seifert_circle_count": GT + "fmt.Println(knots.SeifertCircleCount(&pd))\n",
 "braid_closure": go_w(2, "1, 1, 1") + "pd, err := knots.BraidClosure(&w)\n" + CHK + "fmt.Println(pd.CrossingCount(), pd.ComponentCount())\n",
 "exponent_sum": go_w(3, "1, -2, 1") + "fmt.Println(knots.ExponentSum(&w))\n",
 "handle_reduce": go_w(2, "1, -1, 1") + "r, err := knots.HandleReduce(&w)\n" + CHK + "fmt.Println(r.Letters())\n",
 "is_trivial_braid": go_w(2, "1, -1") + gone("IsTrivialBraid(&w)", "ok"),
 "braids_equal": go_w(2, "1, 1, -1") + go_w(2, "1", "v") + gone("BraidsEqual(&w, &v)", "ok"),
 "sigma_compare": go_w(2, "1") + go_w(2, "1, 1", "v") + gone("SigmaCompare(&w, &v)", "order"),
 "burau_matrix": go_w(2, "1") + "out := make([]knots.LaurentPoly, 4)\nn, err := knots.BurauMatrix(&w, out)\n" + CHK + "fmt.Println(n)\nfor _, p := range out {\n\tlow, _ := p.LowExponent()\n\tfmt.Println(low, p.Coefficients())\n}\n",
 "alexander_polynomial": GT + gpoly("AlexanderPolynomial"), "conway_polynomial": GT + gpoly("ConwayPolynomial"),
 "knot_determinant": GT + gone("KnotDeterminant(&pd)", "d"), "arf_invariant": GT + gone("ArfInvariant(&pd)", "a"),
 "kauffman_bracket": GT + gpoly("KauffmanBracket"), "jones_polynomial": GT + gpoly("JonesPolynomial"),
 "homfly_polynomial": GT + "p, err := knots.HomflyPolynomial(&pd)\n" + CHK + "fmt.Println(p.VRange())\nfmt.Println(p.ZRange())\nfmt.Println(p.Coefficient(2, 0), p.Coefficient(4, 0))\n",
 "braid_index_lower_bound": GT + gone("BraidIndexLowerBound(&pd)"),
 "is_alternating": GT + "fmt.Println(knots.IsAlternating(&pd))\n",
 "kink_count": go_pd(2, "1") + "fmt.Println(knots.KinkCount(&pd))\n",
 "remove_kinks": go_pd(2, "1") + "r, circles, err := knots.RemoveKinks(&pd)\n" + CHK + "fmt.Println(r.CrossingCount(), circles)\n",
 "mirror": GT + "m := knots.Mirror(&pd)\nfmt.Println(knots.Writhe(&pd), knots.Writhe(&m))\n",
 "is_plus_adequate": GT + "fmt.Println(knots.IsPlusAdequate(&pd))\n", "is_minus_adequate": GT + "fmt.Println(knots.IsMinusAdequate(&pd))\n",
 "all_a_state_circles": GT + "fmt.Println(knots.AllAStateCircles(&pd))\n", "all_b_state_circles": GT + "fmt.Println(knots.AllBStateCircles(&pd))\n",
 "fox_coloring_count": GT + gone("FoxColoringCount(&pd, 3)"), "fox_coloring_count_mod": GT + gone("FoxColoringCountMod(&pd, 6)"),
 "is_fox_colorable": GT + gone("IsFoxColorable(&pd, 5)", "ok"), "is_tricolorable": GT + "fmt.Println(knots.IsTricolorable(&pd))\n",
}
def pl_w(s, l, n="$w"): return f"my {n} = BraidWord->new( {s}, [ {l} ] );\n"
def pl_pd(l): return pl_w(2, l) + "my $pd = braid_closure($w);\n"
PT = pl_pd("1, 1, 1")
def YN(c): return f'print {c} ? "yes" : "no", "\\n";\n'
def PR(c): return f'print {c}, "\\n";\n'
def ppoly(c): return f"my $p = {c}($pd);\n" + 'printf "low=%d coeffs=%s\\n", $p->low_exponent, join q{,}, @{ $p->coefficients };\n'
PLEX = {
 "component_count": PT + PR("component_count($pd)"), "writhe": PT + PR("writhe($pd)"),
 "linking_number": pl_pd("1, 1") + PR("linking_number( $pd, 0, 1 )"),
 "seifert_circle_count": PT + PR("seifert_circle_count($pd)"),
 "braid_closure": pl_w(2, "1, 1, 1") + 'my $pd = braid_closure($w);\nprintf "%d %d\\n", $pd->crossing_count, $pd->component_count;\n',
 "exponent_sum": pl_w(3, "1, -2, 1") + PR("exponent_sum($w)"),
 "handle_reduce": pl_w(2, "1, -1, 1") + 'my $r = handle_reduce($w);\nprint join( q{,}, @{ $r->letters } ), "\\n";\n',
 "is_trivial_braid": pl_w(2, "1, -1") + YN("is_trivial_braid($w)"),
 "braids_equal": pl_w(2, "1, 1, -1") + pl_w(2, "1", "$v") + YN("braids_equal( $w, $v )"),
 "sigma_compare": pl_w(2, "1") + pl_w(2, "1, 1", "$v") + PR("sigma_compare( $w, $v )"),
 "burau_matrix": pl_w(2, "1") + 'my @out = (undef) x 4;\nmy $count = burau_matrix( $w, \\@out );\nprint "$count\\n";\nfor my $p (@out) {\n    printf "%d %s\\n", $p->low_exponent // 0, join q{,}, @{ $p->coefficients };\n}\n',
 "alexander_polynomial": PT + ppoly("alexander_polynomial"), "conway_polynomial": PT + ppoly("conway_polynomial"),
 "knot_determinant": PT + PR("knot_determinant($pd)"), "arf_invariant": PT + PR("arf_invariant($pd)"),
 "kauffman_bracket": PT + ppoly("kauffman_bracket"), "jones_polynomial": PT + ppoly("jones_polynomial"),
 "homfly_polynomial": PT + 'my $p = homfly_polynomial($pd);\nprint join( q{,}, @{ $p->v_range } ), "\\n";\nprint join( q{,}, @{ $p->z_range } ), "\\n";\nprint $p->coefficient( 2, 0 ), q{ }, $p->coefficient( 4, 0 ), "\\n";\n',
 "braid_index_lower_bound": PT + PR("braid_index_lower_bound($pd)"),
 "is_alternating": PT + YN("is_alternating($pd)"), "kink_count": pl_pd("1") + PR("kink_count($pd)"),
 "remove_kinks": pl_pd("1") + 'my ( $r, $circles ) = remove_kinks($pd);\nprintf "%d %d\\n", $r->crossing_count, $circles;\n',
 "mirror": PT + 'my $m = mirror($pd);\nprintf "%d %d\\n", writhe($pd), writhe($m);\n',
 "is_plus_adequate": PT + YN("is_plus_adequate($pd)"), "is_minus_adequate": PT + YN("is_minus_adequate($pd)"),
 "all_a_state_circles": PT + PR("all_a_state_circles($pd)"), "all_b_state_circles": PT + PR("all_b_state_circles($pd)"),
 "fox_coloring_count": PT + PR("fox_coloring_count( $pd, 3 )"), "fox_coloring_count_mod": PT + PR("fox_coloring_count_mod( $pd, 6 )"),
 "is_fox_colorable": PT + YN("is_fox_colorable( $pd, 5 )"), "is_tricolorable": PT + YN("is_tricolorable($pd)"),
}
def goex(f): return GOEX[f].rstrip("\n")
def plex(f):
    body = PLEX[f]
    names = sorted(n for n in set(ORDER + ["BraidWord", "braid_closure"]) if re.search(r"(?<![\w$>:])%s\b" % n, body))
    names = sorted(names, key=lambda s: (s[0].islower(), s))
    return ("use Math::RiceMath::Knots qw(" + " ".join(names) + ");\n" + body).rstrip("\n")
def split(out, n):
    segs = re.split(r"^=== \d+\n", out, flags=re.M)[1:]
    assert len(segs) == n
    return [s.rstrip("\n") for s in segs]
def run_go(snips):
    d = pathlib.Path(tempfile.mkdtemp(dir=ROOT / ".scratch"))
    (d / "go.mod").write_text(f"module ex\n\ngo 1.24\n\nrequire ricemath.com/knots v0.0.0\n\nreplace ricemath.com/knots => {ROOT / 'go'}\n")
    src = 'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\n\tknots "ricemath.com/knots"\n)\n\nvar _ = errors.New\n\n'
    for i, s in enumerate(snips): src += "func ex%d() {\n%s\n}\n\n" % (i, s)
    src += "func main() {\n" + "".join('\tfmt.Println("=== %d")\n\tex%d()\n' % (i, i) for i in range(len(snips))) + "}\n"
    (d / "main.go").write_text(src)
    env = dict(os.environ, GOFLAGS="-mod=mod", GOPROXY="off", GOWORK="off", GOTOOLCHAIN="local", CGO_ENABLED="0")
    r = subprocess.run(["go", "run", "."], cwd=d, env=env, capture_output=True, text=True)
    if r.returncode: print(r.stderr); sys.exit(1)
    return split(r.stdout, len(snips))
def run_perl(snips):
    res = []
    for s in snips:
        r = subprocess.run(["perl", "-I", str(ROOT / "perl/lib"), "-Mstrict", "-Mwarnings", "-e", s], capture_output=True, text=True)
        if r.returncode: print(s, r.stderr); sys.exit(1)
        res.append(r.stdout.rstrip("\n"))
    return res
def table_in(f, lang):
    rows = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for name, kind, what, limit in IN[f]:
        rows.append(f"| `{name}` | {TY[kind][lang]} | none (dimensionless) | {what} | {limit} |")
    return "\n".join(rows)
def sec(f, lang, out):
    name = camel(f) if lang == 0 else f
    errs = ERR.get(f)
    if lang == 0:
        call = "```go\n" + GOCALL[f] + "\n```"; ex = goex(f); fence = "go"
        if errs:
            lines = "\n".join(f"  - {'`knots.Err' + k + '`' if k in (IV, NV) else 'An `error`'}. Cause: {c} Correct: {x}" for k, c, x in errs)
            etxt = "The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.\n" + lines
        else:
            etxt = "None. The function returns no `error`."
    else:
        call = "```perl\n" + perlcall(f) + "\n```\n\nModule: `Math::RiceMath::Knots`."; ex = plex(f); fence = "perl"
        if errs:
            lines = "\n".join(f"  - {'`Math::RiceMath::Knots::Error::' + k + '`' if k in (IV, NV) else 'An error object'}. Cause: {c} Correct: {x}" for k, c, x in errs)
            etxt = "The function throws an error object. Catch it with `eval`, as the Errors section shows.\n" + lines
        else:
            etxt = "None. The function does not throw."
    fi = F[f]
    res = RES[f][lang] + ". " + fi["result"]
    s = f"### `{name}`\n\n**In plain words:** {fi['plain']}\n\n"
    s += f"- **Call:**\n\n{call}\n\n- **Inputs:**\n\n{table_in(f, lang)}\n\n- **Result:** {res}\n- **Errors:** {etxt}\n\n"
    s += f"- **Example:**\n\n```{fence}\n{ex}\n```\n\n```text\n{out}\n```\n\n- **Method:** {fi['method']}\n"
    return s
def build(lang):
    snips = [goex(f) if lang == 0 else plex(f) for f in ORDER]
    outs = run_go(snips) if lang == 0 else run_perl(snips)
    return "\n".join(sec(f, lang, o) for f, o in zip(ORDER, outs)), outs
if __name__ == "__main__":
    for lang, fn in ((0, "go.part"), (1, "perl.part")):
        body, outs = build(lang)
        (ROOT / ".scratch" / fn).write_text(body)
        print(fn, len(body), list(zip(ORDER, outs)))

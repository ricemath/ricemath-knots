"""The oracle of ricemath-knots: diagrams, braids and invariants in exact Python integers.

Nothing here shares code with the crate. The conventions are the ones of PLAN.md:

- A PD code is a list of crossings (a, b, c, d) of edge labels 1..2n. Position a is the
  incoming under edge, then b, c, d counterclockwise; c is the outgoing under edge.
- Along each component the labels are consecutive and grow in the direction of the
  orientation (from the largest label of the component back to its smallest).
- A crossing is positive when the over strand goes from position d to position b.
- The empty PD code is the unknot.
- A braid letter +i is the positive crossing of the strands at positions i and i+1, -i the
  negative one. In the closure the strands go up, and the strand that comes from position i
  of a letter +i is the over strand.

Polynomials are dicts {exponent: coefficient} (Laurent, one variable) or
{(v exponent, z exponent): coefficient} (HOMFLY-PT). Route O, route S and the route X helpers
are the functions below; tools/oracle/gen_fixtures.py compares them.
"""

import itertools
from collections.abc import Callable
from fractions import Fraction

import sympy
from sympy.polys.domains import GF
from sympy.polys.matrices import DomainMatrix

Q_LIMIT = 64


class InvalidError(Exception):
    """A PD code or braid word that the crate must refuse (InvalidInput)."""


# ---------------------------------------------------------------- Laurent polynomials


def padd(p: dict, q: dict, s: int = 1) -> dict:
    """Return p + s q."""
    r = dict(p)
    for e, c in q.items():
        r[e] = r.get(e, 0) + s * c
        if r[e] == 0:
            del r[e]
    return r


def pmul(p: dict, q: dict) -> dict:
    """Return p q."""
    r: dict = {}
    for e1, c1 in p.items():
        for e2, c2 in q.items():
            e = e1 + e2 if isinstance(e1, int) else (e1[0] + e2[0], e1[1] + e2[1])
            r[e] = r.get(e, 0) + c1 * c2
    return {e: c for e, c in r.items() if c}


def ppow(p: dict, k: int, one: dict) -> dict:
    """Return p^k (k >= 0)."""
    r = dict(one)
    for _ in range(k):
        r = pmul(r, p)
    return r


def laurent_list(p: dict) -> list:
    """Return the fixture form: [lowest exponent, coefficients from there up]; [] for zero."""
    if not p:
        return []
    lo, hi = min(p), max(p)
    return [lo] + [p.get(e, 0) for e in range(lo, hi + 1)]


def poly2_list(p: dict) -> list:
    """Return the fixture form of a HOMFLY-PT polynomial: [vlo, zlo, vn, zn, row-major]."""
    vs = [k[0] for k in p]
    zs = [k[1] for k in p]
    vlo, zlo = min(vs), min(zs)
    vn, zn = max(vs) - vlo + 1, max(zs) - zlo + 1
    out = [vlo, zlo, vn, zn]
    for i in range(vn):
        out.extend(p.get((vlo + i, zlo + j), 0) for j in range(zn))
    return out


# ---------------------------------------------------------------- oriented diagrams
#
# An oriented crossing is a tuple (ui, uo, oi, oo, positive) of edge ids: the incoming and the
# outgoing under edge, the incoming and the outgoing over edge, and the sign.


def tuple_of(c: tuple) -> tuple:
    """Return the PD tuple (a, b, c, d) of an oriented crossing."""
    ui, uo, oi, oo, pos = c
    return (ui, oo, uo, oi) if pos else (ui, oi, uo, oo)


def relabel(crs: list) -> list:
    """Relabel an oriented diagram as the crate does (PLAN.md design point C4).

    The components are ordered by their smallest id; each starts at its smallest id; labels
    1, 2, ... follow the orientation. Returns the list of oriented crossings with new labels.
    """
    nxt = {}
    for c in crs:
        nxt[c[0]] = c[1]
        nxt[c[2]] = c[3]
    ids = sorted(nxt)
    if sorted(nxt.values()) != ids:
        msg = "each id must be once incoming and once outgoing"
        raise InvalidError(msg)
    new = {}
    label = 1
    for start in ids:
        if start in new:
            continue
        e = start
        while e not in new:
            new[e] = label
            label += 1
            e = nxt[e]
    return [(new[a], new[b], new[c], new[d], p) for a, b, c, d, p in crs]


def faces(tuples: list) -> int:
    """Return the number of faces of the rotation system of a PD code."""
    occ: dict = {}
    for x, t in enumerate(tuples):
        for p, e in enumerate(t):
            occ.setdefault(e, []).append((x, p))
    seen = set()
    count = 0
    for x in range(len(tuples)):
        for p in range(4):
            if (x, p) in seen:
                continue
            count += 1
            d = (x, p)
            while d not in seen:
                seen.add(d)
                e = tuples[d[0]][d[1]]
                o = occ[e]
                other = o[1] if o[0] == d else o[0]
                d = (other[0], (other[1] + 1) % 4)
    return count


def pieces(tuples: list) -> int:
    """Return the number of connected pieces of the 4-valent diagram graph."""
    parent = list(range(len(tuples)))

    def find(a: int) -> int:
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    where: dict = {}
    for x, t in enumerate(tuples):
        for e in t:
            if e in where:
                parent[find(x)] = find(where[e])
            where[e] = x
    return len({find(x) for x in range(len(tuples))})


def validate(tuples: list) -> list:
    """Run the checks of PdCode::new; return the oriented crossings (with signs) or raise."""
    n = len(tuples)
    if n > Q_LIMIT:
        msg = "more than 64 crossings"
        raise InvalidError(msg)
    occ: dict = {}
    for x, t in enumerate(tuples):
        if len(t) != 4:
            msg = "a crossing has 4 labels"
            raise InvalidError(msg)
        for p, e in enumerate(t):
            if not 1 <= e <= 2 * n:
                msg = "label out of range"
                raise InvalidError(msg)
            occ.setdefault(e, []).append((x, p))
    if any(len(v) != 2 for v in occ.values()) or len(occ) != 2 * n:
        msg = "each label twice"
        raise InvalidError(msg)
    if n and faces(tuples) != n + 2 * pieces(tuples):
        msg = "not planar"
        raise InvalidError(msg)
    head = orient(tuples, occ)
    out = []
    for x, t in enumerate(tuples):
        pos = head[t[3]] == (x, 3)
        a, b, c, d = t
        out.append((a, c, d, b, True) if pos else (a, c, b, d, False))
    return out


def walk(tuples: list, occ: dict, e: int, h: tuple) -> list:
    """Walk a component from edge e with its head at occurrence h; return [(edge, head)]."""
    seq = []
    while True:
        seq.append((e, h))
        x, p = h
        tail = (x, (p + 2) % 4)
        e2 = tuples[x][tail[1]]
        o = occ[e2]
        h2 = o[1] if o[0] == tail else o[0]
        if (e2, h2) == seq[0]:
            return seq
        e, h = e2, h2
        if len(seq) > 2 * len(tuples):
            msg = "walk does not close"
            raise InvalidError(msg)


def _under_passes_ok(seq: list, occ: dict) -> bool:
    """Check that the walk enters no crossing at an over slot and leaves none at an under slot."""
    ok = True
    for e, h2 in seq:
        o = occ[e]
        tail = o[1] if o[0] == h2 else o[0]
        if h2[1] == 2 or tail[1] == 0:
            ok = False
    return ok


def orient(tuples: list, occ: dict) -> dict:
    """Orient each component by the label rule and the under passes; return {edge: head}."""
    head: dict = {}
    for m in sorted(occ):
        if m in head:
            continue
        good = []
        for h in occ[m]:
            seq = walk(tuples, occ, m, h)
            k = len(seq)
            if [e for e, _ in seq] != list(range(m, m + k)):
                continue
            ok = _under_passes_ok(seq, occ)
            if k == 1:
                msg = "a component with one edge"
                raise InvalidError(msg)
            if ok:
                good.append(seq)
        if len(good) != 1:
            msg = "orientation is not defined by the labels and the under passes"
            raise InvalidError(msg)
        head.update(dict(good[0]))
    return head


def components(crs: list) -> list:
    """Return the components as sorted label lists, in the order of their smallest label."""
    nxt = {}
    for c in crs:
        nxt[c[0]] = c[1]
        nxt[c[2]] = c[3]
    seen = set()
    comps = []
    for s in sorted(nxt):
        if s in seen:
            continue
        comp = []
        e = s
        while e not in seen:
            seen.add(e)
            comp.append(e)
            e = nxt[e]
        comps.append(sorted(comp))
    return comps


def writhe(crs: list) -> int:
    """Return the sum of the crossing signs."""
    return sum(1 if c[4] else -1 for c in crs)


def linking_number(crs: list, i: int, j: int) -> int:
    """Half the sum of the signs of the crossings between components i and j."""
    comps = components(crs)
    ci, cj = set(comps[i]), set(comps[j])
    s = 0
    for c in crs:
        u, o = c[0], c[2]
        if (u in ci and o in cj) or (u in cj and o in ci):
            s += 1 if c[4] else -1
    return s // 2


# ---------------------------------------------------------------- braids


def check_braid(n: int, word: list) -> None:
    """Run the checks of BraidWord::new."""
    if not 2 <= n <= 16 or len(word) > Q_LIMIT:
        msg = "strands or length"
        raise InvalidError(msg)
    if any(w == 0 or abs(w) >= n for w in word):
        msg = "letter"
        raise InvalidError(msg)


def closure(n: int, word: list) -> list:
    """Return the closure of a braid word as oriented crossings with the labels of the crate."""
    check_braid(n, word)
    touched = set()
    for w in word:
        touched.update((abs(w) - 1, abs(w)))
    if len(touched) != n:
        msg = "a strand with no crossing"
        raise InvalidError(msg)
    cur = list(range(1, n + 1))
    first = list(cur)
    fresh = n + 1
    crs = []
    for w in word:
        i = abs(w) - 1
        a_in, b_in = cur[i], cur[i + 1]
        a_out, b_out = fresh, fresh + 1
        fresh += 2
        cur[i + 1], cur[i] = a_out, b_out
        if w > 0:
            crs.append([b_in, b_out, a_in, a_out, True])
        else:
            crs.append([a_in, a_out, b_in, b_out, False])
    alias = {cur[p]: first[p] for p in range(n)}
    crs = [tuple(alias.get(v, v) if k < 4 else v for k, v in enumerate(c)) for c in crs]
    return relabel(crs)


def exponent_sum(word: list) -> int:
    """Return the sum of the signs of the letters."""
    return sum(1 if w > 0 else -1 for w in word)


def closure_component_count(n: int, word: list) -> int:
    """Route S of the component count of a closure: the cycles of the braid permutation."""
    perm = list(range(n))
    for w in word:
        i = abs(w) - 1
        perm[i], perm[i + 1] = perm[i + 1], perm[i]
    seen = set()
    c = 0
    for s in range(n):
        if s in seen:
            continue
        c += 1
        x = s
        while x not in seen:
            seen.add(x)
            x = perm[x]
    return c


# ---------------------------------------------------------------- Kauffman bracket, Jones


def bracket_state_sum(crs: list) -> dict:
    """Route O: the Kauffman bracket <D> in A by the state sum; <unknot> = 1."""
    tuples = [tuple_of(c) for c in crs]
    n = len(tuples)
    if n == 0:
        return {0: 1}
    delta = {2: -1, -2: -1}
    total: dict = {}
    for state in range(1 << n):
        parent = {e: e for e in range(1, 2 * n + 1)}

        def find(a: int, par: dict = parent) -> int:
            while par[a] != a:
                par[a] = par[par[a]]
                a = par[a]
            return a

        na = 0
        for x, (a, b, c, d) in enumerate(tuples):
            if state >> x & 1:
                pairs = ((a, d), (b, c))
            else:
                na += 1
                pairs = ((a, b), (c, d))
            for p, q in pairs:
                parent[find(p)] = find(q)
        loops = len({find(e) for e in parent})
        term = pmul({na - (n - na): 1}, ppow(delta, loops - 1, {0: 1}))
        total = padd(total, term)
    return total


def jones_from_bracket(br: dict, w: int) -> dict:
    """V in s = t^(1/2): (-A^3)^(-w) <D> with A = t^(-1/4), so A^k = s^(-k/2)."""
    f = {-3 * w: -1 if w % 2 else 1}
    p = pmul(f, br)
    out = {}
    for k, c in p.items():
        if k % 2:
            msg = "odd A power"
            raise ValueError(msg)
        out[-k // 2] = c
    return out


def tl_compose(top: tuple, bottom: tuple, n: int) -> tuple:
    """Compose two Temperley-Lieb diagrams (top above bottom); return (diagram, loops).

    A diagram is a tuple m of 2n points: m[p] is the partner of p; points 0..n-1 are the top,
    n..2n-1 the bottom.
    """
    # Points: top diagram T (0..2n-1), bottom diagram B (2n..4n-1); T bottom i == B top i.
    def partner(p: int) -> int:
        if p < 2 * n:
            return top[p]
        return 2 * n + bottom[p - 2 * n]

    result = [0] * (2 * n)
    ends = list(range(n)) + [3 * n + i for i in range(n)]
    used: set = set()
    for s in ends:
        if s in used:
            continue
        p = s
        used.add(p)
        while True:
            q = partner(p)
            used.add(q)
            g = _tl_glue(q, n)
            if g is None:
                break
            used.add(g)
            p = g
        a = s if s < n else s - 2 * n
        b = q if q < n else q - 2 * n
        result[a] = b
        result[b] = a
    return tuple(result), _tl_loops(partner, used, n)


def _tl_glue(p: int, n: int) -> int | None:
    """Return the point of the other diagram that is glued to p, or None."""
    if n <= p < 2 * n:
        return 2 * n + (p - n)
    if 2 * n <= p < 3 * n:
        return p - 2 * n + n
    return None


def _tl_loops(partner: Callable[[int], int], used: set, n: int) -> int:
    """Count the closed loops among the glued points that no open path used."""
    loops = 0
    for s in range(n, 2 * n):
        if s in used:
            continue
        loops += 1
        p = s
        while p not in used:
            used.add(p)
            q = partner(p)
            used.add(q)
            p = _tl_glue(q, n)
    return loops


def bracket_tl(n: int, word: list) -> dict:
    """Route S: the Kauffman bracket of a braid closure in the Temperley-Lieb algebra."""
    ident = tuple([i + n for i in range(n)] + list(range(n)))
    delta = {2: -1, -2: -1}
    elem = {ident: {0: 1}}
    for w in word:
        i = abs(w) - 1
        e = list(ident)
        e[i], e[i + 1] = i + 1, i
        e[n + i], e[n + i + 1] = n + i + 1, n + i
        cup = tuple(e)
        terms = [(ident, {1: 1}), (cup, {-1: 1})] if w > 0 else [(ident, {-1: 1}), (cup, {1: 1})]
        new: dict = {}
        for d, c in elem.items():
            for g, f in terms:
                r, loops = tl_compose(d, g, n)
                term = pmul(pmul(c, f), ppow(delta, loops, {0: 1}))
                new[r] = padd(new.get(r, {}), term)
        elem = {d: c for d, c in new.items() if c}
    total: dict = {}
    for d, c in elem.items():
        loops = closure_loops(d, n)
        total = padd(total, pmul(c, ppow(delta, loops - 1, {0: 1})))
    return total


def closure_loops(d: tuple, n: int) -> int:
    """Return the loops of the trace closure of a Temperley-Lieb diagram."""
    seen = set()
    loops = 0
    for s in range(2 * n):
        if s in seen:
            continue
        loops += 1
        p = s
        while p not in seen:
            seen.add(p)
            q = d[p]
            seen.add(q)
            p = q + n if q < n else q - n
    return loops


def jones_torus(p: int, q: int) -> dict:
    """Route P: V of the torus knot T(p, q) in s = t^(1/2) (p, q coprime, positive)."""
    num = {0: 1, 2 * (p + 1): -1, 2 * (q + 1): -1, 2 * (p + q): 1}
    den = {0: 1, 4: -1}
    quo = pdiv(num, den)
    return pmul({(p - 1) * (q - 1): 1}, quo)


def pdiv(num: dict, den: dict) -> dict:
    """Exact division of polynomials with exponents >= 0 (raises when not exact)."""
    num = dict(num)
    out: dict = {}
    dl, dc = max(den), den[max(den)]
    while num:
        e = max(num)
        if e < dl or num[e] % dc:
            msg = "not exact"
            raise ValueError(msg)
        q = num[e] // dc
        out[e - dl] = q
        num = padd(num, pmul({e - dl: q}, den), -1)
    return out


# ---------------------------------------------------------------- Alexander, Conway


def arcs(crs: list) -> tuple:
    """Return ({edge: arc}, arc count); an arc runs from an outgoing under edge to an under pass."""
    nxt = {}
    under_start = set()
    for c in crs:
        nxt[c[0]] = c[1]
        nxt[c[2]] = c[3]
        under_start.add(c[1])
    arc = {}
    count = 0
    for s in sorted(under_start):
        e = s
        while True:
            arc[e] = count
            e = nxt[e]
            if e in under_start:
                break
        count += 1
    for comp in components(crs):
        if comp[0] not in arc:
            for e in comp:
                arc[e] = count
            count += 1
    return arc, count


def alexander_matrix(crs: list) -> list:
    """Return the Alexander matrix: one row per crossing, one column per arc; {exp: c}."""
    arc, k = arcs(crs)
    rows = []
    for ui, uo, oi, _oo, pos in crs:
        row = [{} for _ in range(k)]
        o, a_in, a_out = arc[oi], arc[ui], arc[uo]
        row[o] = padd(row[o], {0: 1, 1: -1})
        if pos:
            row[a_in] = padd(row[a_in], {1: 1})
            row[a_out] = padd(row[a_out], {0: -1})
        else:
            row[a_in] = padd(row[a_in], {0: -1})
            row[a_out] = padd(row[a_out], {1: 1})
        rows.append(row)
    return rows


def normalize_alexander(p: dict) -> dict:
    """Shift to a symmetric form and fix the sign so that the value at t = 1 is positive."""
    lo, hi = min(p), max(p)
    if (lo + hi) % 2:
        msg = "not symmetric"
        raise ValueError(msg)
    s = -(lo + hi) // 2
    q = {e + s: c for e, c in p.items()}
    if sum(q.values()) < 0:
        q = {e: -c for e, c in q.items()}
    if any(q.get(-e) != c for e, c in q.items()):
        msg = "not symmetric"
        raise ValueError(msg)
    return q


def bareiss_det(m: list) -> dict:
    """Return the determinant of a square matrix of Laurent polynomials in t (fraction-free)."""
    a = [[dict(x) for x in row] for row in m]
    n = len(a)
    if n == 0:
        return {0: 1}
    sign = 1
    prev = {0: 1}
    for k in range(n - 1):
        piv = next((r for r in range(k, n) if a[r][k]), None)
        if piv is None:
            return {}
        if piv != k:
            a[k], a[piv] = a[piv], a[k]
            sign = -sign
        for i in range(k + 1, n):
            for j in range(k + 1, n):
                t = padd(pmul(a[k][k], a[i][j]), pmul(a[i][k], a[k][j]), -1)
                a[i][j] = ldiv(t, prev)
        prev = a[k][k]
    det = a[n - 1][n - 1]
    return {e: sign * c for e, c in det.items()}


def ldiv(num: dict, den: dict) -> dict:
    """Exact division of Laurent polynomials."""
    if not num:
        return {}
    lo = min(*num, *den)
    a = {e - lo: c for e, c in num.items()}
    b = {e - lo: c for e, c in den.items()}
    dlo = min(b)
    a2 = {e - dlo: c for e, c in a.items()}
    b2 = {e - dlo: c for e, c in b.items()}
    shift = min(a2)
    q = pdiv({e - shift: c for e, c in a2.items()}, b2)
    return {e + shift: c for e, c in q.items()}


def alexander_bareiss(crs: list) -> dict:
    """Route O: the normalized Alexander polynomial of a knot (Bareiss over Z[t])."""
    if not crs:
        return {0: 1}
    m = alexander_matrix(crs)
    minor = [row[:-1] for row in m[:-1]]
    return normalize_alexander(bareiss_det(minor))


def alexander_sympy(crs: list) -> dict:
    """Route X: the same minor, determinant by sympy."""
    if not crs:
        return {0: 1}
    t = sympy.Symbol("t")
    m = alexander_matrix(crs)
    mat = sympy.Matrix([[sum(c * t**e for e, c in x.items()) for x in row[:-1]]
                        for row in m[:-1]])
    det = sympy.expand(mat.det(method="berkowitz"))
    return normalize_alexander(sympy_to_dict(det, t))


def sympy_to_dict(expr: object, t: sympy.Symbol) -> dict:
    """Return a Laurent polynomial in t from a sympy expression."""
    expr = sympy.expand(expr)
    out: dict = {}
    for term in sympy.Add.make_args(expr):
        c, e = term.as_coeff_exponent(t)
        if c != 0:
            out[int(e)] = out.get(int(e), 0) + int(c)
    return {e: c for e, c in out.items() if c}


def alexander_burau(n: int, word: list) -> dict:
    """Route S: det(I - reduced Burau) (1 - t) / (1 - t^n), from the unreduced Burau matrix."""
    t, x = sympy.symbols("t x")
    b = sympy.eye(n)
    for w in word:
        i = abs(w) - 1
        g = sympy.eye(n)
        blk = sympy.Matrix([[1 - t, t], [1, 0]])
        if w < 0:
            blk = blk.inv()
        g[i:i + 2, i:i + 2] = blk
        b = b * g
    b = b.applyfunc(sympy.simplify)
    cp = (x * sympy.eye(n) - b).det(method="berkowitz")
    red = sympy.cancel(sympy.together(cp) / (x - 1))
    val = sympy.cancel(red.subs(x, 1) * (1 - t) / (1 - t**n))
    num, den = sympy.fraction(sympy.together(val))
    num = sympy.expand(num)
    den = sympy.expand(den)
    dd = sympy_to_dict(den, t)
    if len(dd) != 1:
        msg = "Burau route: denominator not a monomial"
        raise ValueError(msg)
    (de, dc), = dd.items()
    nd = sympy_to_dict(num, t)
    out = {}
    for e, c in nd.items():
        if c % dc:
            msg = "Burau route: not exact"
            raise ValueError(msg)
        out[e - de] = c // dc
    return normalize_alexander(out)


def alexander_torus(p: int, q: int) -> dict:
    """Route P: (t^pq - 1)(t - 1) / ((t^p - 1)(t^q - 1)), normalized."""
    num = pmul({p * q: 1, 0: -1}, {1: 1, 0: -1})
    den = pmul({p: 1, 0: -1}, {q: 1, 0: -1})
    return normalize_alexander(pdiv(num, den))


def conway_from_alexander(delta: dict) -> dict:
    """Return the Conway polynomial: Delta(t) = nabla(t^(1/2) - t^(-1/2)).

    The power t^k + t^-k is taken in u = z^2 + 2.
    """
    z2 = {2: 1, 0: 2}
    s = [{0: 2}, z2]
    top = max(delta)
    for _ in range(2, top + 1):
        s.append(padd(pmul(z2, s[-1]), s[-2], -1))
    out = {0: delta.get(0, 0)} if delta.get(0, 0) else {}
    for k in range(1, top + 1):
        if delta.get(k):
            out = padd(out, {e: delta[k] * c for e, c in s[k].items()})
    return out


def determinant(delta: dict) -> int:
    """|Delta(-1)|."""
    return abs(sum(c * (-1) ** (e % 2) for e, c in delta.items()))


# ---------------------------------------------------------------- colourings


def coloring_matrix(crs: list) -> tuple:
    """Return the Fox colouring matrix (rows: crossings; columns: arcs): 2 o - in - out."""
    arc, k = arcs(crs)
    rows = []
    for ui, uo, oi, _oo, _pos in crs:
        row = [0] * k
        row[arc[oi]] += 2
        row[arc[ui]] -= 1
        row[arc[uo]] -= 1
        rows.append(row)
    return rows, k


def nullity_mod_p(rows: list, k: int, p: int) -> int:
    """Route O: k - rank of the matrix over GF(p)."""
    a = [[v % p for v in r] for r in rows]
    rank = 0
    for col in range(k):
        piv = next((r for r in range(rank, len(a)) if a[r][col]), None)
        if piv is None:
            continue
        a[rank], a[piv] = a[piv], a[rank]
        inv = pow(a[rank][col], p - 2, p)
        a[rank] = [v * inv % p for v in a[rank]]
        for r in range(len(a)):
            if r != rank and a[r][col]:
                f = a[r][col]
                a[r] = [(v - f * w) % p for v, w in zip(a[r], a[rank], strict=True)]
        rank += 1
    return k - rank


def colorings_count(crs: list, p: int) -> int:
    """Route O: p^(nullity mod p) Fox p-colourings (p prime); the unknot has p."""
    if not crs:
        return p
    rows, k = coloring_matrix(crs)
    return p ** nullity_mod_p(rows, k, p)


def colorings_brute(crs: list, p: int) -> int:
    """Route S: count the colourings one by one (small cases)."""
    rows, k = coloring_matrix(crs)
    return sum(1 for col in itertools.product(range(p), repeat=k)
               if all(sum(a * b for a, b in zip(r, col, strict=True)) % p == 0 for r in rows))


def colorings_sympy(crs: list, p: int) -> int:
    """Route X: the rank over GF(p) by sympy DomainMatrix."""
    rows, k = coloring_matrix(crs)
    dm = DomainMatrix([[GF(p)(v) for v in r] for r in rows], (len(rows), k), GF(p))
    return p ** (k - dm.rank())


def coloring_det(crs: list) -> int:
    """Route S of the determinant: |det| of the colouring matrix without its last row and column."""
    rows, k = coloring_matrix(crs)
    m = [[Fraction(v) for v in r[: k - 1]] for r in rows[: k - 1]]
    det = Fraction(1)
    n = len(m)
    for c in range(n):
        piv = next((r for r in range(c, n) if m[r][c]), None)
        if piv is None:
            return 0
        if piv != c:
            m[c], m[piv] = m[piv], m[c]
            det = -det
        det *= m[c][c]
        for r in range(c + 1, n):
            f = m[r][c] / m[c][c]
            m[r] = [a - f * b for a, b in zip(m[r], m[c], strict=True)]
    return abs(int(det))


# ---------------------------------------------------------------- HOMFLY-PT


def homfly_skein(crs: list, loops: int = 0) -> dict:
    """Route O: P(v, z) with v^-1 P(L+) - v P(L-) = z P(L0), P(unknot) = 1 (descending skein)."""
    crs = [tuple(c) for c in crs]
    if not crs:
        return unlink(loops or 1)
    bad = first_bad(crs)
    if bad is None:
        return unlink(len(components(crs)) + loops)
    x = bad
    ui, uo, oi, oo, pos = crs[x]
    switched = list(crs)
    switched[x] = (oi, oo, ui, uo, not pos)
    rest, extra = smooth(crs, x)
    p_sw = homfly_skein(switched, loops)
    p_0 = homfly_skein(rest, loops + extra)
    if pos:
        return padd(pmul({(2, 0): 1}, p_sw), pmul({(1, 1): 1}, p_0))
    return padd(pmul({(-2, 0): 1}, p_sw), pmul({(-1, 1): -1}, p_0))


def unlink(c: int) -> dict:
    """((v^-1 - v) / z)^(c - 1)."""
    return ppow({(-1, -1): 1, (1, -1): -1}, c - 1, {(0, 0): 1})


def first_bad(crs: list) -> int | None:
    """Return the first crossing met first as an under pass (components by smallest id)."""
    at_in = {}
    for x, c in enumerate(crs):
        at_in[c[0]] = (x, "u")
        at_in[c[2]] = (x, "o")
    nxt = {}
    for c in crs:
        nxt[c[0]] = c[1]
        nxt[c[2]] = c[3]
    seen = set()
    done = set()
    for s in sorted(nxt):
        if s in done:
            continue
        e = s
        while e not in done:
            done.add(e)
            x, kind = at_in[e]
            if x not in seen:
                seen.add(x)
                if kind == "u":
                    return x
            e = nxt[e]
    return None


def smooth(crs: list, x: int) -> tuple:
    """Return the oriented smoothing of crossing x: (other crossings, free loops it closes)."""
    ui, uo, oi, oo, _ = crs[x]
    rest = [list(c) for k, c in enumerate(crs) if k != x]
    loops = 0

    def sub(old: int, new: int) -> None:
        for c in rest:
            for k in range(4):
                if c[k] == old:
                    c[k] = new

    if ui == oo:
        loops += 1
    else:
        sub(oo, ui)
        if oi == oo:
            oi = ui
        if uo == oo:
            uo = ui
    if oi == uo:
        loops += 1
    else:
        sub(uo, oi)
    return [tuple(c) for c in rest], loops


def hecke_homfly(n: int, word: list) -> dict:
    """Route S: P of a braid closure from the Hecke algebra and the Ocneanu trace."""
    ident = tuple(range(n))
    elem = {ident: {0: 1}}
    for w in word:
        i = abs(w) - 1
        new: dict = {}
        for perm, c in elem.items():
            for p2, f in hecke_right(perm, i):
                new[p2] = padd(new.get(p2, {}), pmul(c, f))
            if w < 0:
                new[perm] = padd(new.get(perm, {}), pmul(c, {1: -1}))
        elem = {k: v for k, v in new.items() if v}
    e = exponent_sum(word)
    total: dict = {}
    memo: dict = {}
    for perm, c in elem.items():
        for (zb, m), tc in trace_basis(perm, memo).items():
            # tau^m c^(n-1) = z^(m-n+1) (1 - v^2)^(n-1-m) v^-(n-1)
            part = ppow({(0, 0): 1, (2, 0): -1}, n - 1 - m, {(0, 0): 1})
            part = pmul(part, {(-(n - 1) + e, m - n + 1 + zb): tc})
            total = padd(total, pmul({(0, k): v for k, v in c.items()}, part))
    return total


def hecke_right(perm: tuple, i: int) -> list:
    """T_w g_i as a list of (permutation, coefficient polynomial in z)."""
    ws = list(perm)
    ws[i], ws[i + 1] = ws[i + 1], ws[i]
    ws = tuple(ws)
    if perm[i] < perm[i + 1]:
        return [(ws, {0: 1})]
    return [(perm, {1: 1}), (ws, {0: 1})]


def trace_basis(perm: tuple, memo: dict) -> dict:
    """Return the Ocneanu trace of T_w as {(z power, tau power): coefficient}; tr(1) = 1."""
    w = tuple(perm)
    while len(w) > 1 and w[-1] == len(w) - 1:
        w = w[:-1]
    if len(w) <= 1:
        return {(0, 0): 1}
    if w in memo:
        return memo[w]
    k = len(w)
    j = w.index(k - 1)
    # w = w' o c_j, c_j = s_(k-2) o .. o s_j maps j -> k-1, w' fixes k-1 (0-based indices)
    cj = list(range(k))
    for s in range(j, k - 1):
        cj = compose(swap(k, s), cj)
    wp = tuple(compose(list(w), inverse(cj)))[: k - 1]
    # T_w = T_w' g_(k-2) g_(k-3) .. g_j; tr(x g_(k-2) y) = tau tr(x y) for x, y in H_(k-1)
    elem = {wp: {(0, 0): 1}}
    for s in range(k - 3, j - 1, -1):
        new: dict = {}
        for p, c in elem.items():
            for p2, f in hecke_right(p, s):
                new[p2] = padd(new.get(p2, {}), pmul(c, {(b, 0): v for b, v in f.items()}))
        elem = {p: c for p, c in new.items() if c}
    out: dict = {}
    for p, c in elem.items():
        out = padd(out, pmul(pmul(c, trace_basis(p, memo)), {(0, 1): 1}))
    memo[w] = out
    return out


def swap(k: int, s: int) -> list:
    """Return the transposition s_s of 0..k-1."""
    p = list(range(k))
    p[s], p[s + 1] = s + 1, s
    return p


def compose(f: list, g: list) -> list:
    """(f o g)(x) = f(g(x))."""
    return [f[g[x]] for x in range(len(g))]


def inverse(f: list) -> list:
    """Return the inverse permutation."""
    r = [0] * len(f)
    for x, y in enumerate(f):
        r[y] = x
    return r


def jones_from_homfly(p: dict) -> dict:
    """V(s) from P: v = s^2, z = s - s^-1 (multiply by z^k, then divide exactly)."""
    k = max(0, -min(b for _a, b in p))
    zp = {1: 1, -1: -1}
    acc: dict = {}
    for (a, b), c in p.items():
        acc = padd(acc, pmul({2 * a: c}, ppow(zp, b + k, {0: 1})))
    return ldiv(acc, ppow(zp, k, {0: 1}))


def conway_from_homfly(p: dict) -> dict:
    """nabla(z) = P(1, z)."""
    out: dict = {}
    for (_a, b), c in p.items():
        out[b] = out.get(b, 0) + c
    return {e: c for e, c in out.items() if c}


# ---------------------------------------------------------------- moves


def mirror(crs: list) -> list:
    """Switch every crossing (the labels stay)."""
    return [(oi, oo, ui, uo, not pos) for ui, uo, oi, oo, pos in crs]


def seifert_circles(crs: list) -> int:
    """Route O: the loops of the oriented smoothing of every crossing."""
    if not crs:
        return 1
    parent = {}

    def find(a: int) -> int:
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    for c in crs:
        for e in c[:4]:
            parent.setdefault(e, e)
    for ui, uo, oi, oo, _ in crs:
        parent[find(ui)] = find(oo)
        parent[find(oi)] = find(uo)
    return len({find(e) for e in parent})


def is_alternating(crs: list) -> bool:
    """Route O: every edge has one under end and one over end."""
    kind: dict = {}
    for ui, uo, oi, oo, _ in crs:
        for e, k in ((ui, "u"), (uo, "u"), (oi, "o"), (oo, "o")):
            kind.setdefault(e, []).append(k)
    return all(sorted(v) == ["o", "u"] for v in kind.values())


def is_alternating_walk(crs: list) -> bool:
    """Route S: walk each component and check the passes alternate."""
    pas = {}
    nxt = {}
    for ui, uo, oi, oo, _ in crs:
        pas[ui] = "u"
        pas[oi] = "o"
        nxt[ui], nxt[oi] = uo, oo
    for comp in components(crs):
        seq = []
        e = comp[0]
        for _ in comp:
            seq.append(pas[e])
            e = nxt[e]
        if any(seq[i] == seq[(i + 1) % len(seq)] for i in range(len(seq))):
            return False
    return True


# ---------------------------------------------------------------- Dehornoy handle reduction


def find_handle_first_end(w: list) -> tuple | None:
    """Find the handle that ends first: (j, k), w[j] = -w[k], no letter of i or i - 1 between."""
    for k, lk in enumerate(w):
        i = abs(lk)
        for j in range(k - 1, -1, -1):
            a = abs(w[j])
            if a == i:
                if w[j] == -lk:
                    return j, k
                break
            if a == i - 1:
                break
    return None


def find_handle_last_start(w: list) -> tuple | None:
    """Route S strategy: the handle that starts last."""
    for j in range(len(w) - 1, -1, -1):
        i = abs(w[j])
        for k in range(j + 1, len(w)):
            a = abs(w[k])
            if a == i:
                if w[k] == -w[j]:
                    return j, k
                break
            if a == i - 1:
                break
    return None


def reduce_handle(w: list, j: int, k: int) -> list:
    """Replace sigma_i^e u sigma_i^-e by u with each sigma_(i+1)^d -> s_(i+1)^-e s_i^d s_(i+1)^e."""
    i = abs(w[j])
    e = 1 if w[j] > 0 else -1
    mid = []
    for x in w[j + 1: k]:
        if abs(x) == i + 1:
            d = 1 if x > 0 else -1
            mid += [-e * (i + 1), d * i, e * (i + 1)]
        else:
            mid.append(x)
    return w[:j] + mid + w[k + 1:]


def handle_reduce(w: list, *, last_start: bool = False, cap: int = 4096) -> list | None:
    """Reduce handles until none is left; None when the word passes cap letters."""
    w = list(w)
    find = find_handle_last_start if last_start else find_handle_first_end
    while True:
        h = find(w)
        if h is None:
            return w
        w = reduce_handle(w, *h)
        if len(w) > cap:
            return None


def sign_of_reduced(w: list) -> int:
    """0 for the empty word, else the sign of the letters of the smallest index."""
    if not w:
        return 0
    m = min(abs(x) for x in w)
    signs = {1 if x > 0 else -1 for x in w if abs(x) == m}
    if len(signs) != 1:
        msg = "reduced word with both signs of its smallest index"
        raise ValueError(msg)
    return signs.pop()


def free_reduce(word: list) -> list:
    """Free reduction of a word in the free group (letters +-1..n)."""
    out: list = []
    for x in word:
        if out and out[-1] == -x:
            out.pop()
        else:
            out.append(x)
    return out


def artin_action(n: int, word: list) -> list:
    """Route S: the images of the free generators x_1..x_n under the braid (Artin action)."""
    img = [[j + 1] for j in range(n)]
    for w in word:
        i = abs(w)
        if w > 0:
            phi = {i: [i, i + 1, -i], i + 1: [i]}
        else:
            phi = {i: [i + 1], i + 1: [-(i + 1), i, i + 1]}
        new = []
        for j in range(n):
            out = []
            for x in phi.get(j + 1, [j + 1]):
                part = img[abs(x) - 1]
                out += part if x > 0 else [-y for y in reversed(part)]
            new.append(free_reduce(out))
        img = new
    return img


def inverse_word(word: list) -> list:
    """Return the inverse braid word."""
    return [-x for x in reversed(word)]

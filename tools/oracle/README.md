# tools/oracle

Python tools that make the fixtures. They need sympy (the system Python of the seed machine has it).
The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: the PD rules of the crate written again (labels, planarity, orientation, signs, relabelling, braid closure), route O (state sum, Bareiss over `Z[t]`, descending skein recursion, elimination modulo p, handle reduction), route S (Temperley-Lieb algebra, Burau matrix, Hecke algebra with the Ocneanu trace, colouring count, a second handle strategy, the Artin action) and route X helpers (sympy). |
| `gen_fixtures.py` | The diagrams (torus links, alternating closures, seeded random braid words, kinks), the refused codes, the rows of every function, the error and limit rows. Writes `exact.tsv` and `MANIFEST`. It stops when route S or X differs from route O or a route P check fails. |

Run from the repository root (about 45 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails
until the generator is run again. Function rows do not run it and do not edit this directory.

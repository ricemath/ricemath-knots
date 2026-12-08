# pyrmathknots

Exact knot and braid invariants for Python: Jones, Alexander, Conway and HOMFLY-PT polynomials,
Kauffman bracket, Fox colorings and the Dehornoy order. The package calls the allocation-free C
library of [ricemath-knots](https://github.com/ricemath/ricemath-knots-rust) through `ctypes`; each
platform wheel holds that library in `pyrmathknots/_lib/`.

```sh
pip install pyrmathknots
```

```python
import pyrmathknots
```

Licence: MIT OR Apache-2.0.

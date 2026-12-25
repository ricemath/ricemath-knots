# Methods of src/braid.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## BraidWord::new

**Definition.** A braid word on `strands` strands is a list of letters. The letter `i` with
`1 <= i < strands` is the generator `sigma_i` and `-i` is its inverse. This section takes that as the
definition of the type.

**What the code does.** It checks, in this order: `strands` is in `2..=16` (else `Error::InvalidInput`,
argument `strands`); there are at most 64 letters (argument `letters`); each letter is not 0 and
`|letter| < strands` (argument `letters`). Then it copies the letters into a fixed array of 64 `i8`.
There is no allocation.

## BraidWord::inverse

**Derivation.** Starting equations of the braid group: `sigma_i sigma_i^-1 = 1` and `sigma_i^-1 sigma_i = 1`
for every generator, and the product is associative. Let `w = l_1 l_2 ... l_k` be a word. Put
`v = (-l_k)(-l_(k-1)) ... (-l_1)`. Then in `w v` the middle pair `l_k (-l_k)` is the identity and can be
removed; then the new middle pair `l_(k-1) (-l_(k-1))` is the identity, and so on for `k` steps by
induction, so `w v = 1`. The same argument from the other side gives `v w = 1`. So `v` is the inverse
of `w`.

**What the code does.** It copies the word, and writes the letters in the reverse order with the
changed sign into the first `len` places. The strand count and the length do not change; there is no error.

## BraidWord accessors

**Definition.** `strands()` is the strand count, `letters()` is the slice of the `len()` letters in order
(the empty slice when the stored length is out of range, which cannot happen for a value made by `new`),
`len()` is the letter count and `is_empty()` is `len() == 0`. They read the stored fields and do not
calculate anything else.

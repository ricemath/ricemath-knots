# @ricemath/knots

Knot and braid invariants in a WebAssembly module, with a small JavaScript wrapper.
The wrapper computes nothing: every value comes from the module.

## Install

```sh
npm install @ricemath/knots
```

## Example (Node 22 or later)

```js
import { load } from '@ricemath/knots';

// No argument: load the knots.wasm file packaged with this module.
const m = await load();
const braid = { strands: 2, letters: [1, 1, 1] };
const pd = m.f64.braidClosure(braid).crossings;
console.log(`determinant: ${m.f64.knotDeterminant(pd)}`);
console.log(`writhe: ${m.f64.writhe(pd)}`);
```

`load(bytes)` also accepts the module bytes or a compiled `WebAssembly.Module`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-knots-rust/blob/dev-001/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your choice. See LICENSE-MIT, LICENSE-APACHE and NOTICE.

import {readFileSync} from 'node:fs';
import {KnotsError, load} from './knots.js';

const m = await load(readFileSync(process.argv[2]));
const braid = {strands: 2, letters: [1, 1, 1]};
const pd = m.f64.braidClosure(braid).crossings;
console.log(`exponent sum: ${m.f64.exponentSum(braid)}`);
console.log(`writhe: ${m.f64.writhe(pd)}`);
const jones = m.f64.jonesPolynomial(pd);
console.log(`Jones: low=${jones.low} coeffs=${jones.coeffs.join(',')}`);
console.log(`determinant: ${m.f64.knotDeterminant(pd)}`);
console.log(`Fox p=3: ${m.f64.foxColoringCount(pd, 3)}`);
try {
  m.f64.foxColoringCount(pd, 4);
  throw new Error('expected an invalid-input error');
} catch (error) {
  if (!(error instanceof KnotsError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}

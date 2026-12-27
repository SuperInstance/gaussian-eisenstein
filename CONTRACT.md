# gaussian-eisenstein — contract

Exact Gaussian and Eisenstein integer arithmetic with UFD prime
factorization and norm certificates. Zero dependencies, MIT.

## Public surface

```rust
pub struct Gaussian { pub re: i64, pub im: i64 }   // a + bi, i^2 = -1
pub struct Eisenstein { pub a: i64, pub b: i64 }   // a + b*omega, omega^2+omega+1 = 0
// arithmetic, norm, divisibility, gcd and prime factorization as methods
// on both types; factorization carries a norm certificate a checker can
// re-verify from the factors alone.
```

## Invariants guaranteed

- Exact integer arithmetic throughout — no floats anywhere in the ring
  operations, so rotation by exact multiples (90° Gaussian, 60°
  Eisenstein) never accumulates drift.
- Factorization is unique up to units (both rings are UFDs) and the norm
  certificate multiplies back to the original element's norm.

## Refusals / errors

- `i64` range is the contract boundary: inputs whose norm or products
  overflow `i64` are outside the supported range (see README limits);
  this crate does not silently switch to bignums or floats.

## When NOT to use

Not float complex arithmetic and not arbitrary algebraic integers: exact
Gaussian/Eisenstein integer arithmetic and UFD factorization only. For
general sensor geometry with floats and uncertainty, use
`sensor-geometry` / `bearing-uncertainty`.

## Not this? Look next

- Float headings/rotations with noise? `sensor-geometry`.
- Exact rational arithmetic in one dimension? Look for a rational crate,
  not this one.

## Goes with

Recipe 07 (exact rotation tracking): sensor-geometry +
gaussian-eisenstein — headings tracked in exact lattice steps where the
geometry allows, floats only where it doesn't.

## Help improve / expand

Add a factorization round-trip property test over a grid of small
elements (factors multiply back, each factor prime by norm test);
done = `cargo test` green.

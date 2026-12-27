# gaussian-eisenstein

**Thesis.** ℤ[i] and ℤ[ω] are Euclidean domains, hence UFDs — factorization is unique up to units/order, and it should ship with a certificate: factors multiply back to an associate of the input, norms multiply to the input norm, each factor is prime by a checkable criterion. Exact integer arithmetic throughout; no floats in any decision (floats only seed a search whose result is verified exactly).

## Theory
- Gaussian norm N(a+bi)=a²+b²; Eisenstein N(a+bω)=a²−ab+b², ω=e^{2πi/3}.
- Splitting: ℤ[i] — 2 ramifies, p≡1 (mod 4) splits, p≡3 (mod 4) inert. ℤ[ω] — 3 ramifies, p≡1 (mod 3) splits, p≡2 (mod 3) inert.
- Primality: norm is a rational prime (deterministic Miller–Rabin for u64), or associate of an inert rational prime.
- Factorization: factor the norm over ℤ, lift each rational prime to prime(s) above it, divide exactly. Canonical associates (first-quadrant / a>0,b≥0 sector).

## Worked example (measured, ProArt + Thor identical)
```
65 = (2+i)(1+2i)(3+2i)(2+3i) in Z[i]; 3+4i = (2+i)^2; 7 = (1+3w)(3+w) in Z[w] (norm 49); 10+5w = (1+2w)(5) with 5 inert. Grid certificates: all Gaussian z in +-30^2 and Eisenstein in +-20^2 factor-multiply-back + norm product exact.
```
Tests: factor–multiply-back + norm certificates over all z in a grid (Gaussian ±30, Eisenstein ±20); splitting laws.

## Limitations
i64 coordinates; norm factorization is trial division (fine to ~10^12 norms, slow beyond — Pollard rho is the documented next step); no gcd/HNF API yet.

## Uniqueness
SCOUTING.md (crates.io verified 2026-12-27): `gaussiant` 14k dl, last 2022; Eisenstein hits were SuperInstance's own. Both rings + UFD factorization + certificates in one maintained crate did not exist.

## Synergy
Exact-arithmetic family with pslq-stern-brocot; Eisenstein integers underlie A₂ lattice quantization in the fleet's sheaf/spectral work. Siblings in multivalued-logic README.

MIT. Zero dependencies.

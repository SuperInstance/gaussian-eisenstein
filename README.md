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

## Not this? Look next

- Need rational approximation or integer relations among reals (π≈355/113, 2·ln2−ln4=0)? Use [pslq-stern-brocot](https://github.com/SuperInstance/pslq-stern-brocot) — this crate factors elements of ℤ[i]/ℤ[ω] exactly and never approximates a real number.
- Need general complex arithmetic with floats? Not here: coordinates are `i64`, decisions are exact, floats only seed a search whose result is verified exactly. Overflow beyond i64 coordinates is refused by the type, not handled.
- Need lattice quantization (A₂) itself? This crate supplies the Eisenstein arithmetic underneath; it contains no quantizer/codec — see [entropy-codec](https://github.com/SuperInstance/entropy-codec) for the coding side.

## Goes with

Recipe: measured constant → [pslq-stern-brocot](https://github.com/SuperInstance/pslq-stern-brocot) `pslq` finds an integer relation → if the relation lives in ℤ[i]/ℤ[ω], factor it here and ship the multiply-back certificate. Exact-arithmetic pair: both crates return checkable certificates (`None`/refusal over fabrication).

## Help improve / expand

- Pollard-rho norm factorization to replace trial division (documented ceiling ~10¹² norms): done when grid certificates (±30 Gaussian, ±20 Eisenstein) still pass and a large-norm timing is measured, not claimed.
- gcd / HNF API: state canonical-associate convention in the signature docs; test gcd divides both inputs exactly.
- Any factorization whose factors do not multiply back to an associate of the input is a bug — file it with the input.

MIT. Zero dependencies.

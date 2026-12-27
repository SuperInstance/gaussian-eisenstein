//! Exact arithmetic and prime factorization in ℤ[i] (Gaussian) and ℤ[ω]
//! (Eisenstein, ω = e^{2πi/3} = (−1+√−3)/2). Both are Euclidean domains, hence
//! UFDs: factorization is unique up to units and order, and every factorization
//! here carries a *norm certificate* — multiply the factors back and compare,
//! and check each factor's norm is a rational prime or the square of an inert
//! rational prime.
//!
//! Rational prime splitting: in ℤ[i], 2 ramifies, p≡1 (mod 4) splits,
//! p≡3 (mod 4) is inert. In ℤ[ω], 3 ramifies, p≡1 (mod 3) splits,
//! p≡2 (mod 3) is inert.
//!
//! Uniqueness (SCOUTING.md, crates.io verified 2026-12-27): `gaussiant` 14k dl,
//! last 2022; no maintained crate offered both rings with UFD factorization
//! and certificates. Eisenstein hits were SuperInstance's own.
#![forbid(unsafe_code)]

fn is_prime_u64(mut n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n % p == 0 {
            return n == p;
        }
    }
    // deterministic Miller-Rabin for u64
    let d0 = n - 1;
    let s = d0.trailing_zeros();
    let d = d0 >> s;
    'outer: for a in [2u64, 325, 9375, 28178, 450775, 9780504, 1795265022] {
        if a % n == 0 {
            continue;
        }
        let mut x = modpow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 0..s - 1 {
            x = ((x as u128 * x as u128) % n as u128) as u64;
            if x == n - 1 {
                continue 'outer;
            }
        }
        return false;
    }
    let _ = &mut n;
    true
}
fn modpow(b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u128;
    let (mut b, m) = (b as u128 % m as u128, m as u128);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    let _ = &mut b;
    r as u64
}
fn factor_u64(mut n: u64) -> Vec<u64> {
    let mut out = Vec::new();
    let mut p = 2u64;
    while p.saturating_mul(p) <= n {
        while n % p == 0 {
            out.push(p);
            n /= p;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if n > 1 {
        out.push(n);
    }
    out
}

// ---------------- Gaussian integers ----------------
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Gaussian {
    pub re: i64,
    pub im: i64,
}
impl Gaussian {
    pub fn new(re: i64, im: i64) -> Self {
        Self { re, im }
    }
    pub fn norm(self) -> i128 {
        self.re as i128 * self.re as i128 + self.im as i128 * self.im as i128
    }
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    pub fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    pub fn units() -> [Self; 4] {
        [
            Self::new(1, 0),
            Self::new(0, 1),
            Self::new(-1, 0),
            Self::new(0, -1),
        ]
    }
    /// Canonical associate: the one in the first quadrant (re>0, im≥0).
    pub fn canonical(self) -> Self {
        Self::units()
            .into_iter()
            .map(|u| self.mul(u))
            .find(|z| z.re > 0 && z.im >= 0)
            .unwrap_or(self)
    }
    /// Exact division if it exists in ℤ[i].
    pub fn div_exact(self, o: Self) -> Option<Self> {
        let n = o.norm();
        if n == 0 {
            return None;
        }
        let num = self.mul(o.conj());
        if num.re as i128 % n == 0 && num.im as i128 % n == 0 {
            Some(Self::new(
                (num.re as i128 / n) as i64,
                (num.im as i128 / n) as i64,
            ))
        } else {
            None
        }
    }
    /// Prime in ℤ[i]: norm is a rational prime, or |z| is a rational prime
    /// p≡3 mod 4 (inert, axis-aligned).
    pub fn is_prime(self) -> bool {
        let n = self.norm();
        if n <= 1 {
            return false;
        }
        if is_prime_u64(n as u64) {
            return true;
        }
        (self.re == 0 || self.im == 0) && {
            let p = (self.re.abs() + self.im.abs()) as u64;
            p % 4 == 3 && is_prime_u64(p)
        }
    }
    /// Factorize into Gaussian primes (canonical associates). Certificate:
    /// product of factors is an associate of self; each factor `is_prime`.
    pub fn factorize(self) -> Vec<Self> {
        if self.norm() <= 1 {
            return vec![];
        }
        let mut rest = self;
        let mut out = Vec::new();
        for p in factor_u64(self.norm() as u64) {
            loop {
                // find a Gaussian prime above p dividing rest
                let cand = gaussian_prime_above(p);
                let mut progressed = false;
                for c in cand {
                    if let Some(q) = rest.div_exact(c) {
                        out.push(c.canonical());
                        rest = q;
                        progressed = true;
                        break;
                    }
                }
                if !progressed {
                    break;
                }
            }
        }
        if rest.norm() > 1 {
            out.push(rest.canonical());
        }
        out
    }
}
fn gaussian_prime_above(p: u64) -> Vec<Gaussian> {
    if p == 2 {
        return vec![Gaussian::new(1, 1)];
    }
    if p % 4 == 3 {
        return vec![Gaussian::new(p as i64, 0)];
    }
    // p = a²+b², search b
    let mut b = 1i64;
    while (b as u64) * (b as u64) < p {
        let a2 = p - (b as u64) * (b as u64);
        let a = (a2 as f64).sqrt() as i64;
        for aa in [a - 1, a, a + 1] {
            if aa > 0 && (aa * aa + b * b) as u64 == p {
                return vec![Gaussian::new(aa, b), Gaussian::new(aa, -b)];
            }
        }
        b += 1;
    }
    vec![]
}

// ---------------- Eisenstein integers ----------------
/// a + bω, ω²+ω+1=0. Norm N = a²−ab+b².
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Eisenstein {
    pub a: i64,
    pub b: i64,
}
impl Eisenstein {
    pub fn new(a: i64, b: i64) -> Self {
        Self { a, b }
    }
    pub fn norm(self) -> i128 {
        let (a, b) = (self.a as i128, self.b as i128);
        a * a - a * b + b * b
    }
    pub fn conj(self) -> Self {
        Self::new(self.a - self.b, -self.b)
    } // ω̄ = ω² = −1−ω
    pub fn add(self, o: Self) -> Self {
        Self::new(self.a + o.a, self.b + o.b)
    }
    pub fn mul(self, o: Self) -> Self {
        // (a+bω)(c+dω) = ac + (ad+bc)ω + bdω², ω²=−1−ω
        Self::new(
            self.a * o.a - self.b * o.b,
            self.a * o.b + self.b * o.a - self.b * o.b,
        )
    }
    pub fn units() -> [Self; 6] {
        [
            Self::new(1, 0),
            Self::new(0, 1),
            Self::new(-1, -1),
            Self::new(-1, 0),
            Self::new(0, -1),
            Self::new(1, 1),
        ]
    }
    /// Canonical associate: a>0, b≥0 sector representative if one exists.
    pub fn canonical(self) -> Self {
        Self::units()
            .into_iter()
            .map(|u| self.mul(u))
            .find(|z| z.a > 0 && z.b >= 0)
            .unwrap_or(self)
    }
    pub fn div_exact(self, o: Self) -> Option<Self> {
        let n = o.norm();
        if n == 0 {
            return None;
        }
        let num = self.mul(o.conj());
        if num.a as i128 % n == 0 && num.b as i128 % n == 0 {
            Some(Self::new(
                (num.a as i128 / n) as i64,
                (num.b as i128 / n) as i64,
            ))
        } else {
            None
        }
    }
    pub fn is_prime(self) -> bool {
        let n = self.norm();
        if n <= 1 {
            return false;
        }
        if is_prime_u64(n as u64) {
            return true;
        }
        // inert: associate of rational prime p≡2 mod 3
        Self::units().into_iter().any(|u| {
            let z = self.mul(u);
            z.b == 0 && z.a > 0 && (z.a as u64) % 3 == 2 && is_prime_u64(z.a as u64)
        })
    }
    pub fn factorize(self) -> Vec<Self> {
        if self.norm() <= 1 {
            return vec![];
        }
        let mut rest = self;
        let mut out = Vec::new();
        for p in factor_u64(self.norm() as u64) {
            loop {
                let mut progressed = false;
                for c in eisenstein_prime_above(p) {
                    if let Some(q) = rest.div_exact(c) {
                        out.push(c.canonical());
                        rest = q;
                        progressed = true;
                        break;
                    }
                }
                if !progressed {
                    break;
                }
            }
        }
        if rest.norm() > 1 {
            out.push(rest.canonical());
        }
        out
    }
}
fn eisenstein_prime_above(p: u64) -> Vec<Eisenstein> {
    if p == 3 {
        return vec![Eisenstein::new(1, -1)];
    } // 1−ω, norm 3
    if p % 3 == 2 {
        return vec![Eisenstein::new(p as i64, 0)];
    }
    // p = a²−ab+b²
    let lim = ((p as f64).sqrt() as i64) + 2;
    for a in -lim..=lim {
        for b in -lim..=lim {
            let z = Eisenstein::new(a, b);
            if z.norm() == p as i128 {
                return vec![z, z.conj()];
            }
        }
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gaussian_factor_certificates() {
        for re in -30..=30 {
            for im in -30..=30 {
                let z = Gaussian::new(re, im);
                if z.norm() <= 1 {
                    continue;
                }
                let fs = z.factorize();
                assert!(fs.iter().all(|f| f.is_prime()), "{z:?} -> {fs:?}");
                let prod = fs.iter().fold(Gaussian::new(1, 0), |a, &f| a.mul(f));
                assert_eq!(prod.canonical(), z.canonical(), "{z:?} -> {fs:?}");
                let pn: i128 = fs.iter().map(|f| f.norm()).product();
                assert_eq!(pn, z.norm());
            }
        }
    }
    #[test]
    fn eisenstein_factor_certificates() {
        for a in -20..=20 {
            for b in -20..=20 {
                let z = Eisenstein::new(a, b);
                if z.norm() <= 1 {
                    continue;
                }
                let fs = z.factorize();
                assert!(fs.iter().all(|f| f.is_prime()), "{z:?} -> {fs:?}");
                let pn: i128 = fs.iter().map(|f| f.norm()).product();
                assert_eq!(pn, z.norm(), "{z:?} -> {fs:?}");
            }
        }
    }
    #[test]
    fn splitting_laws() {
        assert!(Gaussian::new(2, 1).is_prime()); // norm 5 ≡1 mod4 splits
        assert!(Gaussian::new(3, 0).is_prime()); // 3 inert
        assert!(!Gaussian::new(5, 0).is_prime()); // 5 splits
        assert!(Eisenstein::new(2, 0).is_prime()); // 2 inert mod3
        assert!(!Eisenstein::new(7, 0).is_prime()); // 7≡1 mod3 splits
        assert!(Eisenstein::new(1, -1).is_prime()); // ramified 3
    }
}

//! The exact number: a fraction of two whole numbers, always reduced.
//!
//! Fast path: numerator in an i64, denominator in 1..=i64::MAX. Intermediate
//! results are held in an i128, which cannot overflow for those ranges.
//! When a result does not fit, it falls back to big numbers; when a big result
//! fits again, it comes back to the fast path. So every value has one form only.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt;
use std::num::NonZeroU64;

#[derive(Clone, Debug)]
pub enum Num {
    Small(i64, NonZeroU64),
    Big(Box<BigRational>),
}

const ONE: NonZeroU64 = NonZeroU64::MIN;

#[inline]
fn gcd(mut a: u64, mut b: u64) -> u64 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        b >>= b.trailing_zeros();
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            break;
        }
    }
    a << shift
}

/// `n / d` with `d > 0`, already reduced.
#[inline]
fn pack(n: i128, d: i128) -> Num {
    debug_assert!(d > 0);
    if n >= i64::MIN as i128 && n <= i64::MAX as i128 && d <= i64::MAX as i128 {
        Num::Small(n as i64, NonZeroU64::new(d as u64).unwrap())
    } else {
        Num::Big(Box::new(BigRational::new_raw(BigInt::from(n), BigInt::from(d))))
    }
}

#[inline]
fn rem_u64(t: u128, g: u64) -> u64 {
    match u64::try_from(t) {
        Ok(t) => t % g,
        Err(_) => (t % g as u128) as u64,
    }
}

/// a/b + c/d, where `c` already carries the sign of the operation.
#[inline]
fn small_add(a: i64, b: u64, c: i128, d: u64) -> Num {
    if b == 1 && d == 1 {
        return pack(a as i128 + c, 1);
    }
    let g = gcd(b, d);
    let (b1, d1) = (b / g, d / g);
    let t = a as i128 * d1 as i128 + c * b1 as i128;
    if t == 0 {
        return Num::zero();
    }
    if g == 1 {
        return pack(t, b as i128 * d as i128);
    }
    let g2 = gcd(rem_u64(t.unsigned_abs(), g), g);
    pack(t / g2 as i128, b1 as i128 * (d / g2) as i128)
}

#[inline]
fn small_mul(a: i64, b: u64, c: i64, d: u64) -> Num {
    if a == 0 || c == 0 {
        return Num::zero();
    }
    let (ua, uc) = (a.unsigned_abs(), c.unsigned_abs());
    let g1 = if d == 1 { 1 } else { gcd(ua, d) };
    let g2 = if b == 1 { 1 } else { gcd(uc, b) };
    let n = (ua / g1) as i128 * (uc / g2) as i128;
    let n = if (a < 0) != (c < 0) { -n } else { n };
    pack(n, (b / g2) as i128 * (d / g1) as i128)
}

/// (a/b) / (c/d), `c` not zero.
#[inline]
fn small_div(a: i64, b: u64, c: i64, d: u64) -> Num {
    if a == 0 {
        return Num::zero();
    }
    let (ua, uc) = (a.unsigned_abs(), c.unsigned_abs());
    let g1 = gcd(ua, uc);
    let g2 = gcd(d, b);
    let n = (ua / g1) as i128 * (d / g2) as i128;
    let n = if (a < 0) != (c < 0) { -n } else { n };
    pack(n, (b / g2) as i128 * (uc / g1) as i128)
}

impl Num {
    #[inline]
    pub fn zero() -> Num {
        Num::Small(0, ONE)
    }

    #[inline]
    pub fn int(v: i64) -> Num {
        Num::Small(v, ONE)
    }

    pub fn is_small(&self) -> bool {
        matches!(self, Num::Small(..))
    }

    pub fn is_zero(&self) -> bool {
        matches!(self, Num::Small(0, _))
    }

    /// A whole number that fits an i64, or nothing.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Num::Small(n, d) if d.get() == 1 => Some(*n),
            _ => None,
        }
    }

    fn big(&self) -> Cow<'_, BigRational> {
        match self {
            Num::Small(n, d) => Cow::Owned(BigRational::new_raw(BigInt::from(*n), BigInt::from(d.get()))),
            Num::Big(r) => Cow::Borrowed(&**r),
        }
    }

    /// From a reduced big fraction; comes back to the fast path when it fits.
    pub fn from_big(r: BigRational) -> Num {
        if let (Some(n), Some(d)) = (r.numer().to_i64(), r.denom().to_i64()) {
            if d > 0 {
                return Num::Small(n, NonZeroU64::new(d as u64).unwrap());
            }
        }
        Num::Big(Box::new(r))
    }

    #[inline]
    pub fn add(&self, o: &Num) -> Num {
        match (self, o) {
            (Num::Small(a, b), Num::Small(c, d)) => small_add(*a, b.get(), *c as i128, d.get()),
            _ => Num::from_big(&*self.big() + &*o.big()),
        }
    }

    #[inline]
    pub fn sub(&self, o: &Num) -> Num {
        match (self, o) {
            (Num::Small(a, b), Num::Small(c, d)) => small_add(*a, b.get(), -(*c as i128), d.get()),
            _ => Num::from_big(&*self.big() - &*o.big()),
        }
    }

    #[inline]
    pub fn mul(&self, o: &Num) -> Num {
        match (self, o) {
            (Num::Small(a, b), Num::Small(c, d)) => small_mul(*a, b.get(), *c, d.get()),
            _ => Num::from_big(&*self.big() * &*o.big()),
        }
    }

    /// Nothing when dividing by zero.
    #[inline]
    pub fn div(&self, o: &Num) -> Option<Num> {
        if o.is_zero() {
            return None;
        }
        Some(match (self, o) {
            (Num::Small(a, b), Num::Small(c, d)) => small_div(*a, b.get(), *c, d.get()),
            _ => Num::from_big(&*self.big() / &*o.big()),
        })
    }

    #[inline]
    pub fn cmp(&self, o: &Num) -> Ordering {
        match (self, o) {
            (Num::Small(a, b), Num::Small(c, d)) => {
                (*a as i128 * d.get() as i128).cmp(&(*c as i128 * b.get() as i128))
            }
            _ => self.big().cmp(&o.big()),
        }
    }

    /// Reads "12", "-12.50", or "7/3" (whole numbers on both sides of the slash).
    pub fn parse(s: &str) -> Result<Num, String> {
        let s = s.trim();
        if let Some((n, d)) = s.split_once('/') {
            let (n, d) = (parse_dec(n)?, parse_dec(d)?);
            if d.is_zero() {
                return Err(format!("zero denominator: {s}"));
            }
            return Ok(Num::from_big(n / d));
        }
        Ok(Num::from_big(parse_dec(s)?))
    }

    /// The number of decimal digits of numerator and denominator.
    pub fn digits(&self) -> (usize, usize) {
        let b = self.big();
        (b.numer().abs().to_string().len(), b.denom().to_string().len())
    }
}

fn parse_dec(s: &str) -> Result<BigRational, String> {
    let s = s.trim();
    let (neg, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    if (int.is_empty() && frac.is_empty()) || !int.bytes().chain(frac.bytes()).all(|c| c.is_ascii_digit()) {
        return Err(format!("not a number: {s}"));
    }
    let digits = format!("{int}{frac}");
    let n = BigInt::parse_bytes(digits.as_bytes(), 10).ok_or_else(|| format!("not a number: {s}"))?;
    let d = num_traits::pow(BigInt::from(10), frac.len());
    Ok(BigRational::new(if neg { -n } else { n }, d))
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Num::Small(n, d) if d.get() == 1 => write!(f, "{n}"),
            Num::Small(n, d) => write!(f, "{n}/{d}"),
            Num::Big(r) if r.denom().is_one() => write!(f, "{}", r.numer()),
            Num::Big(r) => write!(f, "{}/{}", r.numer(), r.denom()),
        }
    }
}

/// The arithmetic the evaluator needs. Two forms implement it: `Num`, always
/// reduced, and `Raw`, reduced once at the end.
pub trait Arith: Sized {
    fn from_num(n: &Num) -> Self;
    fn dup(&self) -> Self;
    fn add(&self, o: &Self) -> Self;
    fn sub(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    fn div(&self, o: &Self) -> Option<Self>;
    fn cmp(&self, o: &Self) -> Ordering;
    fn into_num(self) -> Num;
}

impl Arith for Num {
    #[inline]
    fn from_num(n: &Num) -> Num {
        n.clone()
    }
    #[inline]
    fn dup(&self) -> Num {
        self.clone()
    }
    #[inline]
    fn add(&self, o: &Num) -> Num {
        Num::add(self, o)
    }
    #[inline]
    fn sub(&self, o: &Num) -> Num {
        Num::sub(self, o)
    }
    #[inline]
    fn mul(&self, o: &Num) -> Num {
        Num::mul(self, o)
    }
    #[inline]
    fn div(&self, o: &Num) -> Option<Num> {
        Num::div(self, o)
    }
    #[inline]
    fn cmp(&self, o: &Num) -> Ordering {
        Num::cmp(self, o)
    }
    #[inline]
    fn into_num(self) -> Num {
        self
    }
}

/// A fraction that is not reduced after each step: `d > 0`, common factors left
/// in. Used inside a long iteration, where reducing at every step costs most of
/// the time; reduced once when the iteration ends. The result is the same number.
pub struct Raw {
    n: BigInt,
    d: BigInt,
}

impl Arith for Raw {
    fn from_num(x: &Num) -> Raw {
        match x {
            Num::Small(n, d) => Raw { n: BigInt::from(*n), d: BigInt::from(d.get()) },
            Num::Big(r) => Raw { n: r.numer().clone(), d: r.denom().clone() },
        }
    }
    fn dup(&self) -> Raw {
        Raw { n: self.n.clone(), d: self.d.clone() }
    }
    fn add(&self, o: &Raw) -> Raw {
        if o.d.is_one() {
            Raw { n: &self.n + &o.n * &self.d, d: self.d.clone() }
        } else if self.d.is_one() {
            Raw { n: &self.n * &o.d + &o.n, d: o.d.clone() }
        } else if self.d == o.d {
            Raw { n: &self.n + &o.n, d: self.d.clone() }
        } else {
            Raw { n: &self.n * &o.d + &o.n * &self.d, d: &self.d * &o.d }
        }
    }
    fn sub(&self, o: &Raw) -> Raw {
        self.add(&Raw { n: -&o.n, d: o.d.clone() })
    }
    fn mul(&self, o: &Raw) -> Raw {
        Raw { n: &self.n * &o.n, d: &self.d * &o.d }
    }
    fn div(&self, o: &Raw) -> Option<Raw> {
        if o.n.is_zero() {
            return None;
        }
        let (n, d) = (&self.n * &o.d, &self.d * &o.n);
        Some(if d.is_negative() { Raw { n: -n, d: -d } } else { Raw { n, d } })
    }
    fn cmp(&self, o: &Raw) -> Ordering {
        (&self.n * &o.d).cmp(&(&o.n * &self.d))
    }
    fn into_num(self) -> Num {
        Num::from_big(BigRational::new(self.n, self.d))
    }
}

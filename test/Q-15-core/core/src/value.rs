//! Values, units, and time, as the standard defines them (form/03,
//! form/06 §2.6 – §2.9, appendix A §2.3 – §2.4), ported from the reference
//! calculator's `values.py`. Three kinds of failure are kept apart, as there:
//! not computable (a result), a notation error, and what is not defined.

use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;
use std::rc::Rc;

pub type Q = BigRational;

pub fn q(n: i64) -> Q {
    Q::from_integer(BigInt::from(n))
}

pub fn qi(n: BigInt) -> Q {
    Q::from_integer(n)
}

/// The floor of a fraction, as Python's `math.floor`.
pub fn floor(x: &Q) -> BigInt {
    x.numer().div_floor(x.denom())
}

#[derive(Clone, Debug)]
pub enum Fail {
    /// Not computable, with its reason kind (06 §2.9): a result.
    NC(String, String),
    /// A rule or example written against the form or the notation.
    Notation(String),
    /// A situation whose meaning the standard has not defined.
    NotDefined(String),
    /// A limit of the calculator (finer than a microsecond).
    Limit(String),
}

pub type R<T> = Result<T, Fail>;

/// A fault planted on purpose (criterion 4): on when the variable CORE_FAULT
/// names its number. Every fault must make the comparison fail
/// (tool/faults.sh).
pub fn fault(n: u32) -> bool {
    std::env::var("CORE_FAULT").map(|v| v == n.to_string()).unwrap_or(false)
}

pub fn nc<T>(kind: &str, detail: impl Into<String>) -> R<T> {
    Err(Fail::NC(kind.to_string(), detail.into()))
}

pub fn notation<T>(msg: impl Into<String>) -> R<T> {
    Err(Fail::Notation(msg.into()))
}

/// The order of the reason kinds of 06 §2.9 (decision 0054), with the two
/// kinds the system's extensions add at the end (format.md).
pub const REASON_ORDER: [&str; 14] = [
    "empty value",
    "division by zero",
    "not single",
    "empty collection",
    "unit mismatch",
    "needs rounding",
    "direction violated",
    "cycle",
    "reversed time",
    "undefined order",
    "redacted",
    "declared by rule",
    "limit of steps reached",
    "outside the domain of the function",
];

pub fn reason_rank(kind: &str) -> usize {
    REASON_ORDER.iter().position(|k| *k == kind).unwrap_or(usize::MAX)
}

// --- Units -------------------------------------------------------------------

/// content/code-lists §3: the unit as the notation writes it, its group, its
/// size in the base unit of the group, and its code in `uniti/unit/Unit`.
const FIXED_UNITS: [(&str, &str, i64, i64, &str); 13] = [
    ("second", "time", 1, 1, "s"),
    ("minute", "time", 60, 1, "min"),
    ("hour", "time", 3600, 1, "h"),
    ("day", "time", 86400, 1, "d"),
    ("week", "time", 604800, 1, "wk"),
    ("month", "calendar", 1, 1, "month"),
    ("year", "calendar", 12, 1, "year"),
    ("g", "mass", 1, 1, "g"),
    ("kg", "mass", 1000, 1, "kg"),
    ("mm", "length", 1, 1000, "mm"),
    ("cm", "length", 1, 100, "cm"),
    ("m", "length", 1, 1, "m"),
    ("km", "length", 1000, 1, "km"),
];

pub const CURRENCIES: [&str; 2] = ["IDR", "USD"];

pub fn unit_group(code: &str) -> R<(String, Option<Q>)> {
    for (c, g, n, d, _) in FIXED_UNITS {
        if c == code {
            return Ok((g.to_string(), Some(Q::new(BigInt::from(n), BigInt::from(d)))));
        }
    }
    if CURRENCIES.contains(&code) {
        return Ok((format!("money:{code}"), None));
    }
    notation(format!("unknown unit: {code}"))
}

pub fn list_code(code: &str) -> R<String> {
    unit_group(code)?;
    for (c, _, _, _, l) in FIXED_UNITS {
        if c == code {
            return Ok(l.to_string());
        }
    }
    Ok(code.to_string())
}

fn quantity_of_group(group: &str) -> &'static str {
    match group {
        "time" | "calendar" => "duration",
        "mass" => "mass",
        "length" => "length",
        _ => "money",
    }
}

/// The unit of a number: codes with their powers, ordered by code.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
pub struct Unit(pub Vec<(String, i64)>);

impl Unit {
    pub fn from_map(m: BTreeMap<String, i64>) -> Unit {
        Unit(m.into_iter().filter(|(_, p)| *p != 0).collect())
    }
    pub fn dimensionless(&self) -> bool {
        self.0.is_empty()
    }
    pub fn multiply(&self, other: &Unit, sign: i64) -> R<Unit> {
        let mut m: BTreeMap<String, i64> = self.0.iter().cloned().collect();
        for (c, p) in &other.0 {
            *m.entry(c.clone()).or_insert(0) += sign * p;
        }
        within_power_limit(Unit::from_map(m))
    }
    pub fn divide(&self, other: &Unit) -> R<Unit> {
        self.multiply(other, -1)
    }
    pub fn power(&self, n: i64) -> R<Unit> {
        within_power_limit(Unit::from_map(self.0.iter().map(|(c, p)| (c.clone(), p * n)).collect()))
    }
}

fn within_power_limit(u: Unit) -> R<Unit> {
    for (c, p) in &u.0 {
        if p.abs() > 3 {
            return nc("unit mismatch", format!("unit {c} to the power {p} (06 §2.8)"));
        }
    }
    Ok(u)
}

/// The quantity of a unit; None when different codes of one quantity would
/// have to cancel (06 §2.8, decision 0054).
pub fn quantity_of(u: &Unit) -> R<Option<BTreeMap<String, i64>>> {
    let mut powers: BTreeMap<String, i64> = BTreeMap::new();
    let mut signs: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    for (c, p) in &u.0 {
        let (group, _) = unit_group(c)?;
        let name = quantity_of_group(&group).to_string();
        *powers.entry(name.clone()).or_insert(0) += p;
        let s = signs.entry(name).or_insert((false, false));
        if *p > 0 {
            s.0 = true
        } else {
            s.1 = true
        }
    }
    if signs.values().any(|(a, b)| *a && *b) {
        return Ok(None);
    }
    Ok(Some(powers.into_iter().filter(|(_, p)| *p != 0).collect()))
}

/// A unit written in a name (appendix A §2.4): `IDR/day`, `cm³/kg`, plurals.
pub fn parse_unit(text: &str) -> R<Unit> {
    let mut m: BTreeMap<String, i64> = BTreeMap::new();
    let mut sign = 1;
    let mut piece = String::new();
    let mut pieces: Vec<(i64, String)> = Vec::new();
    for ch in text.trim().chars() {
        if ch == '/' || ch == '·' {
            pieces.push((sign, std::mem::take(&mut piece)));
            sign = if ch == '/' { -1 } else { 1 };
        } else {
            piece.push(ch);
        }
    }
    pieces.push((sign, piece));
    for (s, mut part) in pieces {
        let mut p = 1;
        if part.ends_with('²') {
            p = 2;
            part.pop();
        } else if part.ends_with('³') {
            p = 3;
            part.pop();
        }
        let part = match part.as_str() {
            "seconds" => "second".to_string(),
            "minutes" => "minute".to_string(),
            "hours" => "hour".to_string(),
            "days" => "day".to_string(),
            "weeks" => "week".to_string(),
            "months" => "month".to_string(),
            "years" => "year".to_string(),
            _ => part,
        };
        unit_group(&part)?;
        *m.entry(part).or_insert(0) += s * p;
    }
    Ok(Unit::from_map(m))
}

pub fn terminates(x: &Q) -> bool {
    let mut d = x.denom().clone();
    for f in [2u32, 5u32] {
        let f = BigInt::from(f);
        while (&d % &f).is_zero() {
            d /= &f;
        }
    }
    d.is_one()
}

// --- Time --------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub y: i64,
    pub m: i64,
    pub d: i64,
}

pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> Date {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    Date { y: if m <= 2 { y + 1 } else { y }, m, d }
}

pub fn month_days(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

impl Date {
    pub fn days(&self) -> i64 {
        days_from_civil(self.y, self.m, self.d)
    }
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }
}

/// An instant: microseconds since 1970 in UTC, and the offset it was written
/// with, in minutes (kept, as Python's aware datetime keeps it).
#[derive(Clone, Copy, Debug)]
pub struct Instant {
    pub us: i128,
    pub off: i64,
}

impl PartialEq for Instant {
    fn eq(&self, o: &Instant) -> bool {
        self.us == o.us
    }
}

pub fn parse_date(s: &str) -> R<Date> {
    let b: Vec<&str> = s.split('-').collect();
    if b.len() != 3 || b[0].len() != 4 || b[1].len() != 2 || b[2].len() != 2 {
        return notation(format!("not a date: {s}"));
    }
    let n = |x: &str| x.parse::<i64>().map_err(|_| Fail::Notation(format!("not a date: {s}")));
    let d = Date { y: n(b[0])?, m: n(b[1])?, d: n(b[2])? };
    if d.m < 1 || d.m > 12 || d.d < 1 || d.d > month_days(d.y, d.m) {
        return notation(format!("not a date: {s}"));
    }
    Ok(d)
}

/// `+07:00` as minutes.
pub fn parse_offset(s: &str) -> R<i64> {
    let bad = || Fail::Notation(format!("not an offset: {s}"));
    let sign = match s.chars().next() {
        Some('+') => 1,
        Some('-') => -1,
        _ => return Err(bad()),
    };
    let (h, m) = s[1..].split_once(':').ok_or_else(bad)?;
    let h: i64 = h.parse().map_err(|_| bad())?;
    let m: i64 = m.parse().map_err(|_| bad())?;
    Ok(sign * (h * 60 + m))
}

pub fn parse_instant(s: &str) -> R<Instant> {
    let bad = || Fail::Notation(format!("not an instant: {s}"));
    let (date, rest) = s.split_once('T').ok_or_else(bad)?;
    let d = parse_date(date)?;
    if rest.len() < 8 {
        return Err(bad());
    }
    let time = &rest[..8];
    let off = parse_offset(&rest[8..])?;
    let t: Vec<i64> = time.split(':').map(|x| x.parse::<i64>()).collect::<Result<_, _>>().map_err(|_| bad())?;
    if t.len() != 3 {
        return Err(bad());
    }
    let local = (d.days() * 86400 + t[0] * 3600 + t[1] * 60 + t[2]) as i128 * 1_000_000;
    Ok(Instant { us: local - off as i128 * 60_000_000, off })
}

/// A date or an instant, as an example or a formula writes it.
pub fn parse_time(s: &str) -> R<Value> {
    if s.contains('T') {
        Ok(Value::Instant(parse_instant(s)?))
    } else {
        Ok(Value::Date(parse_date(s)?))
    }
}

pub fn date_to_instant(d: &Date, zone: i64) -> Instant {
    Instant { us: (d.days() as i128 * 86400 - zone as i128 * 60) * 1_000_000, off: zone }
}

// --- Values ------------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum Value {
    Empty,
    Bool(bool),
    Num(Q, Unit),
    Text(Rc<str>, Option<Rc<str>>),
    Date(Date),
    Instant(Instant),
    Choice(Rc<str>),
    Entity(Rc<str>),
    /// The value of a type fact: the address of a concept.
    Concept(Rc<str>),
    Record(Rc<Vec<(String, Value)>>),
    Coll(Rc<Vec<Value>>, bool),
    Range(Rc<(Value, Value)>),
}

impl Value {
    pub fn num(v: Q) -> Value {
        Value::Num(v, Unit::default())
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }
    pub fn is_time(&self) -> bool {
        matches!(self, Value::Date(_) | Value::Instant(_))
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Empty => "empty",
            Value::Bool(_) => "yes_no",
            Value::Num(..) => "number",
            Value::Text(..) => "text",
            Value::Date(_) => "date",
            Value::Instant(_) => "instant",
            Value::Choice(_) => "choice",
            Value::Entity(_) => "entity",
            Value::Concept(_) => "str",
            Value::Record(_) => "record",
            Value::Coll(..) => "collection",
            Value::Range(_) => "range",
        }
    }
    pub fn text(s: &str, lang: Option<&str>) -> Value {
        Value::Text(Rc::from(s), lang.map(Rc::from))
    }
}

/// `==` as Python reads it on these values: a record is equal only to
/// itself (it has no equality of its own), a date never equals an instant.
pub fn py_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Empty, Value::Empty) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Num(x, u), Value::Num(y, v)) => x == y && u == v,
        (Value::Text(x, l), Value::Text(y, m)) => x == y && l == m,
        (Value::Date(x), Value::Date(y)) => x == y,
        (Value::Instant(x), Value::Instant(y)) => x.us == y.us,
        (Value::Choice(x), Value::Choice(y)) => x == y,
        (Value::Entity(x), Value::Entity(y)) => x == y,
        (Value::Concept(x), Value::Concept(y)) => x == y,
        (Value::Record(x), Value::Record(y)) => Rc::ptr_eq(x, y),
        (Value::Coll(x, o), Value::Coll(y, p)) => o == p && x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| py_eq(a, b)),
        (Value::Range(x), Value::Range(y)) => py_eq(&x.0, &y.0) && py_eq(&x.1, &y.1),
        _ => false,
    }
}

/// The one writing of a number, as the module document writes it.
pub fn number_text(x: &Q) -> String {
    let neg = x.is_negative();
    let x = x.abs();
    let (whole, mut rest) = x.numer().div_rem(x.denom());
    let mut digits = String::new();
    let ten = BigInt::from(10);
    while !rest.is_zero() {
        rest *= &ten;
        let (d, r) = rest.div_rem(x.denom());
        digits.push_str(&d.to_string());
        rest = r;
    }
    format!("{}{}{}", if neg { "-" } else { "" }, whole, if digits.is_empty() { String::new() } else { format!(".{digits}") })
}

pub fn to_i64(x: &BigInt) -> R<i64> {
    x.to_i64().ok_or_else(|| Fail::Limit(format!("a whole number too large: {x}")))
}

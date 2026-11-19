//! Operations on values (form/06 §2.5 – §2.9), ported from the reference
//! calculator's `operations.py`; and the computing part of the system's
//! extensions of the rule language (format.md), from `extensions.py`.

use crate::value::*;
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::rc::Rc;

pub fn require(x: Value, what: &str) -> R<Value> {
    if x.is_empty() {
        return nc("empty value", format!("empty value used for {what}"));
    }
    Ok(x)
}

pub fn as_number(x: Value, what: &str) -> R<(Q, Unit)> {
    match require(x, what)? {
        Value::Num(v, u) => Ok((v, u)),
        other => notation(format!("{what} requires a number, not {}", other.type_name())),
    }
}

pub fn as_yes_no(x: Value, what: &str) -> R<bool> {
    match require(x, what)? {
        Value::Bool(b) => Ok(b),
        other => notation(format!("{what} requires yes/no, not {}", other.type_name())),
    }
}

pub fn as_collection(x: Value, what: &str) -> R<(Rc<Vec<Value>>, bool)> {
    match require(x, what)? {
        Value::Coll(m, o) => Ok((m, o)),
        other => notation(format!("{what} requires a collection, not {}", other.type_name())),
    }
}

pub fn as_range(x: Value, what: &str) -> R<Rc<(Value, Value)>> {
    match require(x, what)? {
        Value::Range(r) => Ok(r),
        other => notation(format!("{what} requires a range, not {}", other.type_name())),
    }
}

/// Both sides with the same unit (CALC-24); a zero without a unit takes the
/// unit of the other side (06 §2.8).
pub fn unify(a: (Q, Unit), b: (Q, Unit), what: &str) -> R<((Q, Unit), (Q, Unit))> {
    if a.1 == b.1 {
        return Ok((a, b));
    }
    if fault(10) {
        return nc("unit mismatch", what.to_string());
    }
    if a.1.dimensionless() && a.0.is_zero() {
        let u = b.1.clone();
        return Ok(((q(0), u), b));
    }
    if b.1.dimensionless() && b.0.is_zero() {
        let u = a.1.clone();
        return Ok((a, (q(0), u)));
    }
    nc("unit mismatch", what.to_string())
}

pub fn instant_of(t: &Value, zone: i64) -> Instant {
    match t {
        Value::Instant(i) => *i,
        Value::Date(d) => date_to_instant(d, zone),
        _ => panic!("instant_of a value that is not a time"),
    }
}

/// Two times compared: a date beside an instant is read as an instant.
pub fn time_cmp(a: &Value, b: &Value, zone: i64) -> Ordering {
    match (a, b) {
        (Value::Date(x), Value::Date(y)) => x.cmp(y),
        _ => instant_of(a, zone).us.cmp(&instant_of(b, zone).us),
    }
}

/// The ordered choices of the system's lists (format.md, "Ordered choices"):
/// each list as its address and its own choices, in order.
pub type Ordered = Vec<(String, Vec<String>)>;

pub fn order(a: Value, b: Value, zone: i64, ordered: &Ordered) -> R<Ordering> {
    let a = require(a, "comparison")?;
    let b = require(b, "comparison")?;
    match (&a, &b) {
        (Value::Num(..), Value::Num(..)) => {
            let (x, y) = unify(as_number(a, "")?, as_number(b, "")?, "comparison")?;
            Ok(x.0.cmp(&y.0))
        }
        _ if a.is_time() && b.is_time() => Ok(time_cmp(&a, &b, zone)),
        (Value::Choice(x), Value::Choice(y)) => {
            for (address, choices) in ordered {
                let module = &address[..address.rfind('/').unwrap_or(0)];
                let names: Vec<String> = choices.iter().map(|c| format!("{module}/{c}")).collect();
                if let (Some(i), Some(j)) = (names.iter().position(|n| **n == **x), names.iter().position(|n| **n == **y)) {
                    return Ok((i as i64 - j as i64).cmp(&0));
                }
            }
            notation(format!("{x} and {y} are not choices of one ordered list"))
        }
        _ => notation(format!("{} and {} cannot be ordered", a.type_name(), b.type_name())),
    }
}

// --- Compute -------------------------------------------------------------------

pub fn add(a: Value, b: Value) -> R<Value> {
    let a = require(a, "+")?;
    if a.is_time() {
        return shift(&a, &as_number(b, "+")?, 1);
    }
    let (x, y) = unify(as_number(a, "+")?, as_number(b, "+")?, "+")?;
    Ok(Value::Num(x.0 + y.0, x.1))
}

pub fn subtract(a: Value, b: Value) -> R<Value> {
    let a = require(a, "−")?;
    if a.is_time() {
        let b = require(b, "−")?;
        if b.is_time() {
            return notation("the distance between two times is written difference(a, b, unit)");
        }
        return shift(&a, &as_number(b, "−")?, -1);
    }
    let (x, y) = unify(as_number(a, "−")?, as_number(b, "−")?, "−")?;
    Ok(Value::Num(x.0 - y.0, x.1))
}

pub fn negate(a: Value) -> R<Value> {
    let (v, u) = as_number(a, "−")?;
    Ok(Value::Num(-v, u))
}

pub fn multiply(a: Value, b: Value) -> R<Value> {
    let (x, u) = as_number(a, "×")?;
    let (y, v) = as_number(b, "×")?;
    Ok(Value::Num(x * y, u.multiply(&v, 1)?))
}

pub fn divide(a: Value, b: Value) -> R<Value> {
    let (x, u) = as_number(a, "÷")?;
    let (y, v) = as_number(b, "÷")?;
    if y.is_zero() {
        return nc("division by zero", "÷");
    }
    Ok(Value::Num(x / y, u.divide(&v)?))
}

pub fn power(a: Value, n: Value) -> R<Value> {
    let (x, u) = as_number(a, "power")?;
    let (e, v) = as_number(n, "power")?;
    if !v.dimensionless() || !e.denom().is_one() {
        return notation("power is only for whole numbers without a unit");
    }
    let e = to_i64(e.numer())?;
    if x.is_zero() && e < 0 {
        return nc("division by zero", "power");
    }
    let unit = u.power(e)?;
    let mut r = q(1);
    let base = if e < 0 { x.recip() } else { x };
    for _ in 0..e.abs() {
        r *= &base;
    }
    Ok(Value::Num(r, unit))
}

pub fn floor_multiple(n: Value, to: Value) -> R<Value> {
    let (x, t) = unify(as_number(n, "floor_multiple")?, as_number(to, "floor_multiple")?, "floor_multiple")?;
    if t.0 <= q(0) {
        return notation("the multiple must be more than zero");
    }
    Ok(Value::Num(qi(floor(&(x.0 / &t.0))) * t.0, t.1))
}

// --- Compare -------------------------------------------------------------------

pub fn equals(a: &Value, b: &Value, zone: i64) -> R<bool> {
    let a = require(a.clone(), "comparison")?;
    let b = require(b.clone(), "comparison")?;
    match (&a, &b) {
        (Value::Num(..), Value::Num(..)) => {
            let (x, y) = unify(as_number(a, "")?, as_number(b, "")?, "=")?;
            Ok(x.0 == y.0)
        }
        _ if a.is_time() && b.is_time() => Ok(time_cmp(&a, &b, zone) == Ordering::Equal),
        (Value::Record(x), Value::Record(y)) => {
            let mut nx: Vec<&String> = x.iter().map(|(k, _)| k).collect();
            let mut ny: Vec<&String> = y.iter().map(|(k, _)| k).collect();
            nx.sort();
            ny.sort();
            if nx != ny {
                return Ok(false);
            }
            for n in nx {
                let va = &x.iter().find(|(k, _)| k == n).unwrap().1;
                let vb = &y.iter().find(|(k, _)| k == n).unwrap().1;
                if !equals(va, vb, zone)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        (Value::Coll(x, o), Value::Coll(y, p)) => {
            if x.len() != y.len() {
                return Ok(false);
            }
            if *o && *p {
                for (m, n) in x.iter().zip(y.iter()) {
                    if !equals(m, n, zone)? {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            let mut remaining: Vec<&Value> = y.iter().collect();
            for m in x.iter() {
                let mut found = None;
                for (i, n) in remaining.iter().enumerate() {
                    if equals(m, n, zone)? {
                        found = Some(i);
                        break;
                    }
                }
                match found {
                    Some(i) => {
                        remaining.remove(i);
                    }
                    None => return Ok(false),
                }
            }
            Ok(true)
        }
        (Value::Range(x), Value::Range(y)) => Ok(equals(&x.0, &y.0, zone)? && equals(&x.1, &y.1, zone)?),
        (Value::Bool(x), Value::Bool(y)) => Ok(x == y),
        (Value::Text(..), Value::Text(..)) | (Value::Choice(_), Value::Choice(_)) | (Value::Entity(_), Value::Entity(_)) => {
            Ok(py_eq(&a, &b))
        }
        _ => notation(format!("comparing {} with {}", a.type_name(), b.type_name())),
    }
}

pub fn compare(op: &str, a: Value, b: Value, zone: i64, ordered: &Ordered) -> R<bool> {
    match op {
        "equal" => equals(&a, &b, zone),
        "not_equal" => Ok(!equals(&a, &b, zone)?),
        _ => {
            let c = order(a, b, zone, ordered)?;
            Ok(match op {
                "less" => c == Ordering::Less,
                "at_most" => c != Ordering::Greater,
                "greater" => c == Ordering::Greater,
                _ => c != Ordering::Less,
            })
        }
    }
}

pub fn within(x: Value, y: Value, zone: i64) -> R<bool> {
    let y = require(y, "in")?;
    match &y {
        Value::Range(r) => {
            let t = require(x, "in")?;
            if !t.is_time() {
                return notation(format!("{} in a range", t.type_name()));
            }
            Ok(time_cmp(&r.0, &t, zone) != Ordering::Greater && time_cmp(&t, &r.1, zone) == Ordering::Less)
        }
        Value::Coll(m, _) => {
            for n in m.iter() {
                if equals(&x, n, zone)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        _ => notation(format!("in requires a range or a collection, not {}", y.type_name())),
    }
}

// --- Collect and summarize -------------------------------------------------------

pub fn single(k: Value) -> R<Value> {
    let (m, _) = as_collection(k, "single")?;
    if m.len() != 1 {
        return nc("not single", format!("the collection holds {} members", m.len()));
    }
    Ok(m[0].clone())
}

pub fn count(k: Value) -> R<Value> {
    let (m, _) = as_collection(k, "count")?;
    Ok(Value::num(q(m.len() as i64)))
}

pub fn sum_values(values: Vec<Value>) -> R<Value> {
    let mut total = (q(0), Unit::default());
    for x in values {
        let (t, y) = unify(total, as_number(x, "sum")?, "sum")?;
        total = (t.0 + y.0, t.1);
    }
    Ok(Value::Num(total.0, total.1))
}

pub fn pick(values: Vec<Value>, what: &str, sign: i64, zone: i64, ordered: &Ordered) -> R<Value> {
    if values.is_empty() {
        return nc("empty collection", format!("{what} over an empty collection"));
    }
    let mut it = values.into_iter();
    let mut result = require(it.next().unwrap(), what)?;
    for x in it {
        let mut x = require(x, what)?;
        if let (Value::Num(..), Value::Num(..)) = (&x, &result) {
            let (a, b) = unify(as_number(x, what)?, as_number(result, what)?, what)?;
            x = Value::Num(a.0, a.1);
            result = Value::Num(b.0, b.1);
        }
        let c = order(x.clone(), result.clone(), zone, ordered)?;
        let c = match c {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        };
        if c * sign > 0 {
            result = x;
        }
    }
    Ok(result)
}

pub fn group_by(pairs: Vec<(Value, Value)>, ordered: bool, zone: i64) -> R<Value> {
    let mut groups: Vec<(Value, Vec<Value>)> = Vec::new();
    for (member, key) in pairs {
        let mut placed = false;
        for (k, members) in groups.iter_mut() {
            if equals(k, &key, zone)? {
                members.push(member.clone());
                placed = true;
                break;
            }
        }
        if !placed {
            let key = require(key, "group")?;
            groups.push((key, vec![member]));
        }
    }
    Ok(Value::Coll(
        Rc::new(
            groups
                .into_iter()
                .map(|(k, a)| Value::Record(Rc::new(vec![("key".into(), k), ("members".into(), Value::Coll(Rc::new(a), ordered))])))
                .collect(),
        ),
        false,
    ))
}

pub fn merge(parts: Vec<Value>, ordered: bool) -> R<Value> {
    let mut members = Vec::new();
    for k in parts {
        let (m, _) = as_collection(k, "each_merged")?;
        members.extend(m.iter().cloned());
    }
    Ok(Value::Coll(Rc::new(members), ordered))
}

/// Two values no operation can tell apart: the same type, unit, offset, and
/// order of a collection.
pub fn identical(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Record(x), Value::Record(y)) => {
            let mut nx: Vec<&String> = x.iter().map(|(k, _)| k).collect();
            let mut ny: Vec<&String> = y.iter().map(|(k, _)| k).collect();
            nx.sort();
            ny.sort();
            nx == ny
                && nx.iter().all(|n| {
                    identical(&x.iter().find(|(k, _)| k == *n).unwrap().1, &y.iter().find(|(k, _)| k == *n).unwrap().1)
                })
        }
        (Value::Coll(x, o), Value::Coll(y, p)) => o == p && x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| identical(a, b)),
        (Value::Range(x), Value::Range(y)) => identical(&x.0, &y.0) && identical(&x.1, &y.1),
        (Value::Instant(x), Value::Instant(y)) => x.us == y.us && x.off == y.off,
        _ => py_eq(a, b),
    }
}

// --- Time -------------------------------------------------------------------------

pub fn add_months(t: &Date, n: i64) -> Date {
    let total = t.m - 1 + n;
    let y = t.y + total.div_floor(&12);
    let m = total.mod_floor(&12) + 1;
    Date { y, m, d: t.d.min(if fault(7) { 28 } else { month_days(y, m) }) }
}

fn time_code(u: &Unit, what: &str) -> R<(String, Q)> {
    if u.0.len() != 1 || u.0[0].1 != 1 {
        return nc("unit mismatch", format!("{what} with a unit not one time code"));
    }
    let (group, factor) = unit_group(&u.0[0].0)?;
    if group != "time" && group != "calendar" {
        return nc("unit mismatch", format!("{what} with a unit not of time"));
    }
    Ok((group, factor.unwrap()))
}

pub fn shift(t: &Value, length: &(Q, Unit), sign: i64) -> R<Value> {
    let (group, factor) = time_code(&length.1, "shifting a time")?;
    let amount = &length.0 * factor * q(sign);
    if group == "calendar" {
        let d = match t {
            Value::Instant(_) => return nc("unit mismatch", "an instant shifted by months"),
            Value::Date(d) => d,
            _ => unreachable!(),
        };
        if !amount.denom().is_one() {
            return nc("unit mismatch", "a date shifted by a part of a month");
        }
        return Ok(Value::Date(add_months(d, to_i64(amount.numer())?)));
    }
    match t {
        Value::Instant(i) => {
            let micros = amount * q(1_000_000);
            if !micros.denom().is_one() {
                return Err(Fail::Limit("calculator limit: finer than a microsecond".into()));
            }
            Ok(Value::Instant(Instant { us: i.us + to_i64(micros.numer())? as i128, off: i.off }))
        }
        Value::Date(d) => {
            let days = amount / q(86400);
            if !days.denom().is_one() {
                return nc("unit mismatch", "a date shifted by a part of a day");
            }
            Ok(Value::Date(civil_from_days(d.days() + to_i64(days.numer())?)))
        }
        _ => unreachable!(),
    }
}

fn whole_months(a: &Date, b: &Date) -> i64 {
    if b < a {
        return -whole_months(b, a);
    }
    let mut n = (b.y - a.y) * 12 + b.m - a.m;
    while add_months(a, n) > *b {
        n -= 1;
    }
    n
}

pub fn difference(a: Value, b: Value, s: &Unit, zone: i64) -> R<Value> {
    let a = require(a, "difference")?;
    let b = require(b, "difference")?;
    if !(a.is_time() && b.is_time()) {
        return notation(format!("difference between {} and {}", a.type_name(), b.type_name()));
    }
    let (group, factor) = time_code(s, "difference")?;
    let (a, b) = uniform(a, b, zone);
    if group == "calendar" {
        let (x, y) = match (&a, &b) {
            (Value::Date(x), Value::Date(y)) => (x, y),
            _ => return nc("unit mismatch", "the difference of two instants in months"),
        };
        // int(Fraction(months) / factor): toward zero
        let v = q(whole_months(x, y)) / factor;
        return Ok(Value::Num(qi(v.trunc().to_integer()), s.clone()));
    }
    let micros: i128 = match (&a, &b) {
        (Value::Date(x), Value::Date(y)) => (y.days() - x.days()) as i128 * 86_400_000_000,
        (Value::Instant(x), Value::Instant(y)) => y.us - x.us,
        _ => unreachable!(),
    };
    let seconds = Q::new(BigInt::from(micros), BigInt::from(1_000_000));
    Ok(Value::Num(seconds / factor, s.clone()))
}

pub fn uniform(a: Value, b: Value, zone: i64) -> (Value, Value) {
    if matches!(a, Value::Instant(_)) != matches!(b, Value::Instant(_)) {
        (Value::Instant(instant_of(&a, zone)), Value::Instant(instant_of(&b, zone)))
    } else {
        (a, b)
    }
}

pub fn make_range(a: Value, b: Value, zone: i64) -> R<Value> {
    let a = require(a, "range")?;
    let b = require(b, "range")?;
    if !(a.is_time() && b.is_time()) {
        return notation(format!("range from {} to {}", a.type_name(), b.type_name()));
    }
    let (a, b) = uniform(a, b, zone);
    if time_cmp(&b, &a, zone) == Ordering::Less {
        return nc("reversed time", "a range that ends before it starts");
    }
    Ok(Value::Range(Rc::new((a, b))))
}

pub fn span(r: Value, s: &Unit, zone: i64) -> R<Value> {
    let r = as_range(r, "span")?;
    difference(r.0.clone(), r.1.clone(), s, zone)
}

pub fn overlap(r1: Value, r2: Value, zone: i64) -> R<Value> {
    let r1 = as_range(r1, "overlap")?;
    let r2 = as_range(r2, "overlap")?;
    let mut points = vec![r1.0.clone(), r1.1.clone(), r2.0.clone(), r2.1.clone()];
    if points.iter().any(|p| matches!(p, Value::Instant(_))) {
        points = points.iter().map(|p| Value::Instant(instant_of(p, zone))).collect();
    }
    let start = if time_cmp(&points[0], &points[2], zone) == Ordering::Less { points[2].clone() } else { points[0].clone() };
    let end = if time_cmp(&points[3], &points[1], zone) == Ordering::Less { points[3].clone() } else { points[1].clone() };
    if time_cmp(&start, &end, zone) == Ordering::Less {
        Ok(Value::Range(Rc::new((start, end))))
    } else {
        Ok(Value::Empty)
    }
}

pub fn split(r: Value, step: Value, zone: i64) -> R<Value> {
    let r = as_range(r, "split")?;
    let step = as_number(step, "split")?;
    if step.0 <= q(0) {
        return notation("the split step must be more than zero");
    }
    let point_at = |k: i64| shift(&r.0, &(&step.0 * q(k), step.1.clone()), 1);
    let mut slices = Vec::new();
    let mut k = 0;
    loop {
        let start = point_at(k)?;
        if time_cmp(&start, &r.1, zone) != Ordering::Less {
            break;
        }
        let next = point_at(k + 1)?;
        let end = if time_cmp(&next, &r.1, zone) == Ordering::Less { next } else { r.1.clone() };
        slices.push(Value::Range(Rc::new((start, end))));
        k += 1;
    }
    Ok(Value::Coll(Rc::new(slices), true))
}

// --- Units --------------------------------------------------------------------------

fn split_money(u: &Unit) -> R<(BTreeMap<String, i64>, BTreeMap<String, i64>)> {
    let (mut money, mut other) = (BTreeMap::new(), BTreeMap::new());
    for (c, p) in &u.0 {
        if unit_group(c)?.0.starts_with("money:") {
            money.insert(c.clone(), *p);
        } else {
            other.insert(c.clone(), *p);
        }
    }
    Ok((money, other))
}

fn dimensions_and_factor(parts: &BTreeMap<String, i64>) -> R<(BTreeMap<String, i64>, Q)> {
    let mut dim: BTreeMap<String, i64> = BTreeMap::new();
    let mut factor = q(1);
    for (c, p) in parts {
        let (group, f) = unit_group(c)?;
        *dim.entry(group).or_insert(0) += p;
        let f = f.unwrap();
        for _ in 0..p.abs() {
            if *p > 0 {
                factor *= &f;
            } else {
                factor /= &f;
            }
        }
    }
    Ok((dim.into_iter().filter(|(_, p)| *p != 0).collect(), factor))
}

pub fn convert(n: Value, to: &Unit) -> R<Value> {
    let (v, u) = as_number(n, "convert")?;
    if &u == to {
        return Ok(Value::Num(v, u));
    }
    let (fm, fo) = split_money(&u)?;
    let (tm, to_) = split_money(to)?;
    let (fd, ff) = dimensions_and_factor(&fo)?;
    let (td, tf) = dimensions_and_factor(&to_)?;
    if fd != td || fm != tm {
        return nc("unit mismatch", "cannot be converted");
    }
    Ok(Value::Num(v * ff / tf, to.clone()))
}

pub fn unit_as_choice(u: &Unit) -> R<Value> {
    if u.0.len() != 1 || u.0[0].1 != 1 {
        return notation("not one unit code of the list (03 §2.3)");
    }
    Ok(Value::Choice(Rc::from(format!("uniti/unit/{}", list_code(&u.0[0].0)?))))
}

pub fn unit_of(n: Value) -> R<Value> {
    let (_, u) = as_number(n, "unit_of")?;
    if u.dimensionless() {
        return Ok(Value::Empty);
    }
    if u.0.len() != 1 || u.0[0].1 != 1 {
        return nc("unit mismatch", "unit_of: the unit is not one code");
    }
    unit_as_choice(&u)
}

pub fn append_item(k: Value, x: Value) -> R<Value> {
    let (m, o) = as_collection(k, "append")?;
    if !o {
        return notation("append requires an ordered collection");
    }
    let mut v: Vec<Value> = m.as_ref().clone();
    v.push(x);
    Ok(Value::Coll(Rc::new(v), true))
}

pub fn with_part(r: Value, name: &str, value: Value) -> R<Value> {
    match require(r, "with")? {
        Value::Record(parts) => {
            if !parts.iter().any(|(k, _)| k == name) {
                return notation(format!("the record has no part {name:?}"));
            }
            Ok(Value::Record(Rc::new(parts.iter().map(|(k, v)| (k.clone(), if k == name { value.clone() } else { v.clone() })).collect())))
        }
        other => notation(format!("with requires a record, not {}", other.type_name())),
    }
}

pub fn get_part(x: Value, name: &str) -> R<Value> {
    match &x {
        Value::Empty => Ok(Value::Empty),
        Value::Record(parts) => match parts.iter().find(|(k, _)| k == name) {
            Some((_, v)) => Ok(v.clone()),
            None => notation(format!("the record has no part {name:?}")),
        },
        Value::Range(r) if name == "start" => Ok(r.0.clone()),
        Value::Range(r) if name == "end" => Ok(r.1.clone()),
        _ => notation(format!("{} has no part {name:?}", x.type_name())),
    }
}

// --- The extensions: functions with a written precision (format.md) --------------------

pub const OUTSIDE: &str = "outside the domain of the function";
pub const LIMIT: &str = "limit of steps reached";

fn ten_pow(d: u32) -> Q {
    qi(BigInt::from(10).pow(d))
}

/// The largest multiple of p not more than the true value, from bounds
/// tightened until both fall on the same multiple.
pub fn floored(bounds: &dyn Fn(u32) -> R<(Q, Q)>, p: &Q) -> R<Q> {
    let mut digits = 30u32;
    loop {
        let (low, high) = bounds(digits)?;
        let a = floor(&(low / p));
        let b = floor(&(high / p));
        if a == b {
            return Ok(qi(if fault(11) { a + 1 } else { a }) * p);
        }
        digits *= 2;
    }
}

fn atan_small(x: &Q, digits: u32) -> (Q, Q) {
    if x.is_negative() {
        let (l, h) = atan_small(&-x, digits);
        return (-h, -l);
    }
    let eps = ten_pow(digits).recip();
    let mut total = q(0);
    let mut k: i64 = 0;
    let mut pw = x.clone();
    loop {
        let term = &pw / q(2 * k + 1);
        if term < eps {
            return if k % 2 == 0 { (total.clone(), total + term) } else { (&total - term, total) };
        }
        if k % 2 == 0 {
            total += term;
        } else {
            total -= term;
        }
        pw = pw * x * x;
        k += 1;
    }
}

pub fn pi_bounds(digits: u32) -> (Q, Q) {
    let (al, ah) = atan_small(&Q::new(1.into(), 5.into()), digits + 3);
    let (bl, bh) = atan_small(&Q::new(1.into(), 239.into()), digits + 3);
    (q(16) * &al - q(4) * &bh, q(16) * ah - q(4) * bl)
}

pub fn atan_bounds(x: &Q, digits: u32) -> (Q, Q) {
    if x.is_negative() {
        let (l, h) = atan_bounds(&-x, digits);
        return (-h, -l);
    }
    if *x <= Q::new(1.into(), 2.into()) {
        return atan_small(x, digits);
    }
    let (pl, ph) = pi_bounds(digits);
    if *x <= q(2) {
        let (l, h) = atan_small(&((x - q(1)) / (x + q(1))), digits);
        return (pl / q(4) + l, ph / q(4) + h);
    }
    let (l, h) = atan_small(&x.recip(), digits);
    (pl / q(2) - h, ph / q(2) - l)
}

pub fn sin_cos_bounds(x: &Q, digits: u32, sine: bool) -> R<(Q, Q)> {
    if x.abs() > q(1000) {
        return notation("the stand-in computes sin and cos only up to 1,000 radians");
    }
    let eps = ten_pow(digits).recip();
    let mut k: i64 = if sine { 1 } else { 0 };
    let mut term = if sine { x.clone() } else { q(1) };
    let mut total = q(0);
    loop {
        if term.abs() < eps && q(k) > x.abs() {
            return Ok((&total - term.abs(), &total + term.abs()));
        }
        total += &term;
        term = -term * x * x / q((k + 1) * (k + 2));
        k += 2;
    }
}

pub fn exp_bounds(x: &Q, digits: u32) -> (Q, Q) {
    if x.is_negative() {
        let (l, h) = exp_bounds(&-x, digits);
        return (h.recip(), l.recip());
    }
    let mut x = x.clone();
    let mut halvings = 0u32;
    while x > Q::new(1.into(), 2.into()) {
        x /= q(2);
        halvings += 1;
    }
    let eps = ten_pow(digits + halvings).recip();
    let (mut total, mut term, mut k) = (q(0), q(1), 0i64);
    while term >= eps {
        total += &term;
        k += 1;
        term = term * &x / q(k);
    }
    let (mut low, mut high) = (total.clone(), total + q(2) * term);
    for _ in 0..halvings {
        low = &low * &low;
        high = &high * &high;
    }
    (low, high)
}

fn atanh_small(z: &Q, digits: u32) -> (Q, Q) {
    if z.is_negative() {
        let (l, h) = atanh_small(&-z, digits);
        return (-h, -l);
    }
    let eps = ten_pow(digits).recip();
    let (mut total, mut k, mut pw) = (q(0), 0i64, z.clone());
    loop {
        let term = &pw / q(2 * k + 1);
        if term < eps {
            let tail = term / (q(1) - z * z);
            return (total.clone(), total + tail);
        }
        total += term;
        pw = pw * z * z;
        k += 1;
    }
}

pub fn ln_bounds(x: &Q, digits: u32) -> (Q, Q) {
    let mut x = x.clone();
    let mut halvings: i64 = 0;
    while x > Q::new(4.into(), 3.into()) {
        x /= q(2);
        halvings += 1;
    }
    while x < Q::new(2.into(), 3.into()) {
        x *= q(2);
        halvings -= 1;
    }
    let (low, high) = atanh_small(&((&x - q(1)) / (&x + q(1))), digits);
    let (tl, th) = atanh_small(&Q::new(1.into(), 3.into()), digits);
    let h = q(2 * halvings);
    if halvings >= 0 {
        (q(2) * low + &h * tl, q(2) * high + h * th)
    } else {
        (q(2) * low + &h * th, q(2) * high + h * tl)
    }
}

/// The largest whole k with k^n ≤ y.
pub fn integer_root(y: &BigInt, n: u32) -> BigInt {
    let mut low = BigInt::zero();
    let mut high = BigInt::one();
    while high.pow(n) <= *y {
        high *= 2;
    }
    while &high - &low > BigInt::one() {
        let mid: BigInt = (&low + &high) / 2;
        if mid.pow(n) <= *y {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

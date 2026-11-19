//! The system's forms in the core (stage 4.3): mappings, read rules, agent
//! workflows, and reactions as far as their meaning is decided. Ported from
//! the stand-ins of step 2 (`../Q-15-module-format/tool/`: `mappings.py`,
//! `read_rules.py`, `workflows.py`, `reactions.py`), which apply only what is
//! decided (D-133); every condition and value is asked of the core's own
//! evaluator, on the core's own facts. The neutral form of each example is
//! the one `tool/forms.py` writes for the stand-ins.

use crate::actions::*;
use crate::eval::*;
use crate::examples::*;
use crate::gate::*;
use crate::json::{canonical, obj, J};
use crate::link::{At, Want};
use crate::model::{meaning, Item, Kind};
use crate::ops;
use crate::store::*;
use crate::value::*;
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{Signed, Zero};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

/// The modules that are the organisation's own: told to the tool, since no
/// document says it (as `read_rules.OWN`).
pub const OWN: [&str; 2] = ["nusantara/app", "nusantara/pricing"];

/// Every fact recorded, as known.
const ALL: Instant = Instant { us: i128::MAX / 4, off: 0 };

/// What stops an example: the document is at fault (a problem), the mapping
/// rejects a message, or the evaluator fails.
#[derive(Debug)]
pub enum X {
    Problem(String),
    Rejected(&'static str),
    Fail(Fail),
}

impl From<Fail> for X {
    fn from(f: Fail) -> X {
        X::Fail(f)
    }
}

type RX<T> = Result<T, X>;

fn problem<T>(msg: impl Into<String>) -> RX<T> {
    Err(X::Problem(msg.into()))
}

fn leak(x: J) -> &'static J {
    Box::leak(Box::new(x))
}

/// A formula of a card at the level of meaning, as the evaluator reads it.
fn formula(x: &J) -> R<&'static J> {
    Ok(leak(meaning(x).map_err(Fail::Notation)?))
}

fn arr(x: Option<&J>) -> &[J] {
    x.and_then(|v| v.as_arr()).map(|a| a.as_slice()).unwrap_or(&[])
}

fn pairs(x: Option<&J>) -> &[(String, J)] {
    x.and_then(|v| v.as_obj()).map(|a| a.as_slice()).unwrap_or(&[])
}

fn get<'j>(x: &'j [(String, J)], k: &str) -> Option<&'j J> {
    x.iter().find(|(n, _)| n == k).map(|(_, v)| v)
}

fn is_true(x: Option<&J>) -> bool {
    x.map(|v| v.is_true()).unwrap_or(false)
}

fn form(c: &J) -> &str {
    s(c, "form").unwrap_or("")
}

/// The cards of a module, in the order its document writes them.
fn cards<'s>(set: &'s Set<'s>, m: usize) -> &'s [Item] {
    &set.pool.modules[m].content
}

fn card<'s>(set: &'s Set<'s>, m: usize, name: &str) -> Option<&'s J> {
    set.pool.modules[m].item(name).map(|i| &i.card)
}

// --- Times, as the stand-ins write them ---------------------------------------------

fn two(n: i128) -> String {
    format!("{n:02}")
}

/// An instant in the zone `off`, as Python's `isoformat` writes it.
fn iso_at(us: i128, off: i64) -> String {
    let local = us + off as i128 * 60_000_000;
    let secs = local.div_euclid(1_000_000);
    let frac = local.rem_euclid(1_000_000);
    let d = civil_from_days(secs.div_euclid(86400) as i64);
    let t = secs.rem_euclid(86400);
    let sign = if off < 0 { '-' } else { '+' };
    format!(
        "{:04}-{:02}-{:02}T{}:{}:{}{}{}{}:{}",
        d.y,
        d.m,
        d.d,
        two(t / 3600),
        two(t % 3600 / 60),
        two(t % 60),
        if frac != 0 { format!(".{frac:06}") } else { String::new() },
        sign,
        two(off.abs() as i128 / 60),
        two(off.abs() as i128 % 60)
    )
}

fn utc_iso(us: i128) -> String {
    iso_at(us, 0)
}

/// An instant as Python's `datetime.fromisoformat` reads the forms these
/// documents use: seconds optional, a fraction, `Z` or an offset. None for a
/// time with no offset.
fn iso_instant(text: &str) -> Option<Instant> {
    let (date, rest) = text.split_once('T')?;
    let d = parse_date(date).ok()?;
    let at = rest.find(|c| c == '+' || c == '-' || c == 'Z')?;
    let (time, zone) = rest.split_at(at);
    let off = if zone == "Z" { 0 } else { parse_offset(zone).ok()? };
    let (hms, frac) = match time.split_once('.') {
        Some((a, b)) => (a, b),
        None => (time, ""),
    };
    let t: Vec<i128> = hms.split(':').map(|x| x.parse::<i128>()).collect::<Result<_, _>>().ok()?;
    if !(2..=3).contains(&t.len()) || hms.split(':').any(|x| x.len() != 2) || t[0] > 23 || t[1] > 59 || t.get(2).copied().unwrap_or(0) > 59 {
        return None;
    }
    let mut us: i128 = 0;
    if !frac.is_empty() {
        if frac.len() > 6 || !frac.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        us = format!("{frac:0<6}").parse().ok()?;
    }
    let local = (d.days() as i128 * 86400 + t[0] * 3600 + t[1] * 60 + t.get(2).copied().unwrap_or(0)) * 1_000_000 + us;
    Some(Instant { us: local - off as i128 * 60_000_000, off })
}

/// `mappings._utc`: an instant in UTC; a date as it is.
fn utc_text(text: &str) -> String {
    if !text.contains('T') {
        return text.to_string();
    }
    match iso_instant(text) {
        Some(i) => utc_iso(i.us),
        None => text.to_string(),
    }
}

/// Every `{"instant": …}` in UTC.
fn utc_walk(x: &J) -> J {
    match x {
        J::Obj(p) => {
            if p.len() == 1 && p[0].0 == "instant" {
                if let Some(t) = p[0].1.as_str() {
                    return obj(vec![("instant", J::s(&utc_text(t)))]);
                }
            }
            J::Obj(p.iter().map(|(k, v)| (k.clone(), utc_walk(v))).collect())
        }
        J::Arr(a) => J::Arr(a.iter().map(utc_walk).collect()),
        other => other.clone(),
    }
}

fn sorted_bag(mut items: Vec<J>) -> J {
    items.sort_by_key(canonical);
    J::Arr(items)
}

// --- The starting facts, as "in force" reads them -----------------------------------

fn store_of(run: &Run) -> Store {
    Store::new(run.facts.clone(), run.actions.clone(), run.zone)
}

/// The values in force of a property on an entity at `t`, as known now —
/// the stand-ins' `State.in_force`, on the core's facts.
fn in_force(run: &Run, store: &Store, entity: &Rc<str>, property: &str, t: &Value) -> RX<Vec<Value>> {
    let (address, single) = if property == "type" {
        (TYPE_PROPERTY.to_string(), false)
    } else {
        match run.set.find(run.module, property, Want::Any) {
            Ok(p) if run.set.pool.item(p).kind == Kind::Property => {
                let many = run.set.pool.item(p).value_type.as_ref().map(|v| v.many).unwrap_or(false);
                (run.set.pool.address(p), !many)
            }
            _ => return Ok(vec![]),
        }
    };
    Ok(store.valid_facts(entity, &address, t, ALL, single).into_iter().map(|f| store.facts[f].value.clone()).collect())
}

/// The concept named, from a module, below the concept `of`.
fn below(set: &Set, type_value: &Value, of: &str) -> bool {
    match type_value {
        Value::Concept(a) => set.is_a(a, of).unwrap_or(false),
        _ => false,
    }
}

fn concept_address(set: &Set, m: usize, name: &str) -> Option<String> {
    set.find(m, name, Want::Concept).ok().map(|c| set.pool.address(c))
}

/// The one entity an organisation's setting names: an outside system.
fn setting_entity(run: &Run, store: &Store, setting: &str, t: &Value) -> RX<String> {
    let mut values = BTreeSet::new();
    for e in store.entities_all() {
        for v in in_force(run, store, &e, setting, t)? {
            if let Value::Entity(x) = v {
                values.insert(x.to_string());
            }
        }
    }
    if values.len() != 1 {
        return problem(format!("the setting {setting:?} names {} entities, not one", values.len()));
    }
    Ok(values.into_iter().next().unwrap())
}

// --- A message as it is written ------------------------------------------------------

/// A JSON message: its numbers kept as they are written (`mappings.Digits`).
#[derive(Clone, Debug)]
enum Msg {
    Null,
    Bool(bool),
    Str(String),
    Num(String),
    Arr(Vec<Msg>),
    Obj(Vec<(String, Msg)>),
}

struct MsgReader<'t> {
    b: &'t [u8],
    i: usize,
    text: &'t str,
}

impl<'t> MsgReader<'t> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn value(&mut self, depth: usize) -> Result<Msg, ()> {
        if depth > 900 {
            return Err(());
        }
        self.ws();
        let rest = &self.b[self.i..];
        match rest.first() {
            Some(b'{') => {
                self.i += 1;
                let mut out: Vec<(String, Msg)> = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Msg::Obj(out));
                }
                loop {
                    self.ws();
                    if self.b.get(self.i) != Some(&b'"') {
                        return Err(());
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return Err(());
                    }
                    self.i += 1;
                    let v = self.value(depth + 1)?;
                    if out.iter().any(|(x, _)| *x == k) {
                        return Err(());
                    }
                    out.push((k, v));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Msg::Obj(out));
                        }
                        _ => return Err(()),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut out = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Msg::Arr(out));
                }
                loop {
                    out.push(self.value(depth + 1)?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Msg::Arr(out));
                        }
                        _ => return Err(()),
                    }
                }
            }
            Some(b'"') => Ok(Msg::Str(self.string()?)),
            _ if rest.starts_with(b"true") => {
                self.i += 4;
                Ok(Msg::Bool(true))
            }
            _ if rest.starts_with(b"false") => {
                self.i += 5;
                Ok(Msg::Bool(false))
            }
            _ if rest.starts_with(b"null") => {
                self.i += 4;
                Ok(Msg::Null)
            }
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let start = self.i;
                let digits = |r: &mut MsgReader| {
                    let s = r.i;
                    while r.b.get(r.i).map(|c| c.is_ascii_digit()).unwrap_or(false) {
                        r.i += 1;
                    }
                    r.i - s
                };
                if self.b[self.i] == b'-' {
                    self.i += 1;
                }
                if self.b.get(self.i) == Some(&b'0') {
                    self.i += 1;
                } else if digits(self) == 0 {
                    return Err(());
                }
                if self.b.get(self.i) == Some(&b'.') {
                    let save = self.i;
                    self.i += 1;
                    if digits(self) == 0 {
                        self.i = save;
                    }
                }
                if matches!(self.b.get(self.i), Some(b'e' | b'E')) {
                    let save = self.i;
                    self.i += 1;
                    if matches!(self.b.get(self.i), Some(b'+' | b'-')) {
                        self.i += 1;
                    }
                    if digits(self) == 0 {
                        self.i = save;
                    }
                }
                Ok(Msg::Num(self.text[start..self.i].to_string()))
            }
            _ => Err(()),
        }
    }
    fn string(&mut self) -> Result<String, ()> {
        self.i += 1;
        let mut out: Vec<u16> = Vec::new();
        loop {
            let c = *self.b.get(self.i).ok_or(())?;
            match c {
                b'"' => {
                    self.i += 1;
                    return String::from_utf16(&out).map_err(|_| ());
                }
                b'\\' => {
                    let e = *self.b.get(self.i + 1).ok_or(())?;
                    self.i += 2;
                    let ch = match e {
                        b'"' => '"' as u16,
                        b'\\' => '\\' as u16,
                        b'/' => '/' as u16,
                        b'b' => 8,
                        b'f' => 12,
                        b'n' => 10,
                        b'r' => 13,
                        b't' => 9,
                        b'u' => {
                            let h = self.text.get(self.i..self.i + 4).ok_or(())?;
                            self.i += 4;
                            u16::from_str_radix(h, 16).map_err(|_| ())?
                        }
                        _ => return Err(()),
                    };
                    out.push(ch);
                }
                c if c < 0x20 => return Err(()),
                _ => {
                    let len = match c {
                        0..=0x7f => 1,
                        0xc0..=0xdf => 2,
                        0xe0..=0xef => 3,
                        _ => 4,
                    };
                    let piece = self.text.get(self.i..self.i + len).ok_or(())?;
                    out.extend(piece.encode_utf16());
                    self.i += len;
                }
            }
        }
    }
}

fn read_message(text: &str) -> RX<Msg> {
    let mut r = MsgReader { b: text.as_bytes(), i: 0, text };
    let v = r.value(0).map_err(|_| X::Rejected("not_readable"))?;
    r.ws();
    if r.i != r.b.len() {
        return Err(X::Rejected("not_readable"));
    }
    match v {
        Msg::Obj(_) => Ok(v),
        _ => Err(X::Rejected("not_readable")),
    }
}

/// The field at a path; None where it is not there, or is null.
fn at<'m>(node: &'m Msg, path: &[J]) -> Option<&'m Msg> {
    let mut node = node;
    for name in path {
        let name = name.as_str().unwrap_or("");
        match node {
            Msg::Obj(p) => match p.iter().find(|(k, _)| k == name) {
                Some((_, v)) => node = v,
                None => return None,
            },
            _ => return None,
        }
    }
    match node {
        Msg::Null => None,
        v => Some(v),
    }
}

/// A text as it is; a number as its digits are written.
fn as_text(v: &Msg) -> RX<String> {
    match v {
        Msg::Str(s) | Msg::Num(s) => Ok(s.clone()),
        _ => Err(X::Rejected("not_a_value")),
    }
}

/// A decimal as Python's `Decimal` reads it: digits, a point, an exponent.
fn decimal_exact(text: &str) -> Option<Q> {
    let (mantissa, exp) = match text.find(|c| c == 'e' || c == 'E') {
        Some(i) => (&text[..i], text[i + 1..].parse::<i64>().ok()?),
        None => (text, 0),
    };
    let (neg, m) = match mantissa.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, mantissa.strip_prefix('+').unwrap_or(mantissa)),
    };
    let (a, b) = m.split_once('.').unwrap_or((m, ""));
    if (a.is_empty() && b.is_empty()) || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()) || exp.abs() > 10_000 {
        return None;
    }
    let n: BigInt = format!("{a}{b}").parse().ok()?;
    let e = exp - b.len() as i64;
    let ten = BigInt::from(10);
    let x = if e >= 0 { Q::from_integer(n * num_traits::pow(ten, e as usize)) } else { Q::new(n, num_traits::pow(ten, (-e) as usize)) };
    Some(if neg { -x } else { x })
}

fn plain_number(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let (a, b) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    !a.is_empty() && a.bytes().all(|c| c.is_ascii_digit()) && b.map(|b| !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit())).unwrap_or(true)
}

/// A JSON number, or a text written as a number: read from its digits.
fn as_number(v: &Msg) -> RX<Q> {
    let x = match v {
        Msg::Num(d) => decimal_exact(d),
        Msg::Str(s) if plain_number(s) => decimal_exact(s),
        _ => None,
    };
    x.ok_or(X::Rejected("not_a_number"))
}

fn number_value(x: &Q, unit: Option<&J>) -> J {
    let mut p = vec![("number", J::s(&number_text(x)))];
    if let Some(u) = unit {
        if u.as_obj().map(|o| !o.is_empty()).unwrap_or(false) {
            p.push(("unit", u.clone()));
        }
    }
    obj(p)
}

fn date_only(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// A date or an instant from one of the four formats; an instant in UTC, to
/// the second (the stand-in writes it in the example's zone; one writing).
fn as_time(v: &Msg, format: &str, zone: i64) -> RX<J> {
    let bad = || X::Rejected("not_a_time");
    match format {
        "iso_date" => {
            if let Msg::Str(s) = v {
                if date_only(s) {
                    if let Ok(d) = parse_date(s) {
                        return Ok(obj(vec![("date", J::s(&d.iso()))]));
                    }
                }
            }
            Err(bad())
        }
        "iso_instant" => {
            if let Msg::Str(s) = v {
                if s.contains('T') {
                    if let Some(i) = iso_instant(s) {
                        let local = i.us + zone as i128 * 60_000_000;
                        let cut = local - local.rem_euclid(1_000_000) - zone as i128 * 60_000_000;
                        return Ok(obj(vec![("instant", J::s(&utc_iso(cut)))]));
                    }
                }
            }
            Err(bad())
        }
        _ => {
            let n = as_number(v).map_err(|_| bad())? / q(if format == "unix_milliseconds" { 1000 } else { 1 });
            let secs = floor(&n);
            let secs: i128 = num_traits::ToPrimitive::to_i128(&secs).ok_or_else(bad)?;
            if !(-62_135_596_800..=253_402_300_799).contains(&(secs + zone as i128 * 60)) {
                return Err(bad());
            }
            Ok(obj(vec![("instant", J::s(&utc_iso(secs * 1_000_000)))]))
        }
    }
}

// --- A message -> the call of a kind of action (mappings.apply) ---------------------

fn find_entities(run: &Run, store: &Store, concept: Option<&str>, property: &str, text: &str, t: &Value) -> RX<Vec<String>> {
    let of = concept.map(|c| concept_address(run.set, run.module, c));
    let mut hits = Vec::new();
    for e in store.entities_all() {
        if let Some(of) = &of {
            let types = in_force(run, store, &e, "type", t)?;
            let fits = match of {
                Some(a) => types.iter().any(|v| below(run.set, v, a)),
                None => false,
            };
            if !fits {
                continue;
            }
        }
        let found = in_force(run, store, &e, property, t)?.iter().any(|v| matches!(v, Value::Text(x, _) if &**x == text));
        if found {
            hits.push(e.to_string());
        }
    }
    Ok(hits)
}

struct Mapper<'r, 'a> {
    run: &'r mut Run<'a>,
    store: Store,
    m: usize,
    zone: i64,
    chosen: String,
    t_find: Value,
    about: Option<String>,
    made: usize,
}

impl<'r, 'a> Mapper<'r, 'a> {
    fn content(&self, name: &str) -> Option<&'a J> {
        card(self.run.set, self.m, name)
    }

    fn value_of(&self, part: &str, g: &J, src: &J, context: &Msg) -> RX<Option<J>> {
        if let Some(v) = src.get("value") {
            return Ok(Some(v.clone()));
        }
        let v = match at(context, arr(src.get("field"))) {
            Some(v) => v,
            None => return Ok(None),
        };
        if src.has("codes") {
            let text = as_text(v)?;
            for row in arr(src.get("codes")) {
                if s(row, "code") == Some(text.as_str()) {
                    return Ok(Some(obj(vec![("choice", row.get("choice").cloned().unwrap_or(J::Null))])));
                }
            }
            if let Some(o) = src.get("otherwise").filter(|_| !fault(26)) {
                return Ok(Some(obj(vec![("choice", o.clone())])));
            }
            return Err(X::Rejected("unknown_code"));
        }
        if src.has("scale") || src.has("unit") {
            let n = as_number(v)?;
            let scale = decimal_exact(s(src, "scale").unwrap_or("1")).unwrap_or_else(|| q(1));
            if fault(19) {
                // through a machine fraction, as the stand-in's fault of M7
                let f = number_text(&n).parse::<f64>().unwrap_or(0.0) * number_text(&scale).parse::<f64>().unwrap_or(0.0);
                return Ok(Some(number_value(&decimal_exact(&format!("{f:?}")).unwrap_or(n), src.get("unit"))));
            }
            return Ok(Some(number_value(&(n * scale), src.get("unit"))));
        }
        if let Some(f) = s(src, "time") {
            return Ok(Some(as_time(v, f, self.zone)?));
        }
        let property = s(g, "property").unwrap_or("");
        let pc = match self.content(property) {
            Some(c) if form(c) == "property" => c,
            _ => return problem(format!("{}: the property of the part {part:?} is not in the document", self.chosen)),
        };
        if let Some(by) = s(src, "find") {
            let to = pc.get("type").and_then(|t| s(t, "to"));
            let found = find_entities(self.run, &self.store, to, by, &as_text(v)?, &self.t_find)?;
            if found.len() != 1 {
                return Err(X::Rejected(if found.is_empty() { "entity_not_found" } else { "several_entities" }));
            }
            return Ok(Some(obj(vec![("entity", J::s(&found[0]))])));
        }
        match pc.get("type").and_then(|t| s(t, "type")) {
            Some("text") => Ok(Some(obj(vec![("text", J::s(&as_text(v)?))]))),
            Some("number") => Ok(Some(number_value(&as_number(v)?, None))),
            Some("yes_no") => match v {
                Msg::Bool(b) => Ok(Some(obj(vec![("yes_no", J::Bool(*b))]))),
                _ => Err(X::Rejected("not_a_value")),
            },
            other => problem(format!("{}: the part {part:?} is a {}, and needs a change", self.chosen, other.unwrap_or("None"))),
        }
    }
}

/// The call that the message of an example becomes (`mappings.apply`).
fn apply(run: &mut Run, m: usize, c: &J) -> RX<J> {
    let set = run.set;
    let zone = run.zone;
    let message = c.get("message").cloned().unwrap_or(J::Null);
    let received = s(&message, "received").unwrap_or("").to_string();
    let root = read_message(s(&message, "text").unwrap_or(""))?;
    let incoming: Vec<(&str, &J)> =
        cards(set, m).iter().filter(|i| form(&i.card) == "incoming_mapping").map(|i| (i.name.as_str(), &i.card)).collect();
    let answers: BTreeSet<&str> =
        cards(set, m).iter().filter(|i| form(&i.card) == "outgoing_mapping").filter_map(|i| s(&i.card, "answer")).collect();
    let mut about = None;
    let (chosen, sender) = if s(c, "kind") == Some("answer") {
        let send = c.get("send").cloned().unwrap_or(J::Null);
        let out = card(set, m, s(&send, "mapping").unwrap_or(""));
        let out = match out {
            Some(o) if form(o) == "outgoing_mapping" && o.has("answer") => o,
            _ => return problem("the message sent names no mapping for its answer"),
        };
        let chosen = s(out, "answer").unwrap().to_string();
        let sender = out.get("destination").and_then(|d| s(d, "system")).map(|x| x.to_string());
        let mapping = match incoming.iter().find(|(n, _)| *n == chosen) {
            Some((_, mp)) => *mp,
            None => return problem(format!("no incoming mapping {chosen:?}")),
        };
        match &sender {
            Some(x) if s(mapping, "sender") == Some(x.as_str()) => {}
            _ => return problem("the answer is read by a mapping of another sender"),
        }
        about = s(&send, "about").map(|x| x.to_string());
        (chosen, sender.unwrap())
    } else {
        let sender = s(&message, "sender").unwrap_or("").to_string();
        let fitting: Vec<&str> = incoming
            .iter()
            .filter(|(n, mp)| s(mp, "sender") == Some(sender.as_str()) && !answers.contains(n) && matches(mp, &root))
            .map(|(n, _)| *n)
            .collect();
        if fitting.is_empty() {
            return Err(X::Rejected("no_mapping"));
        }
        if fitting.len() > 1 {
            return Err(X::Rejected("several_mappings"));
        }
        (fitting[0].to_string(), sender)
    };
    let mapping = incoming.iter().find(|(n, _)| *n == chosen).unwrap().1;
    let kind_name = s(mapping, "action_kind").unwrap_or("");
    let kind = match card(set, m, kind_name) {
        Some(k) if form(k) == "action_kind" => k,
        _ => return problem(format!("{chosen}: its kind of action is not in the document")),
    };
    let received_t = parse_time(&received).map_err(X::Fail)?;
    let received_t = Value::Instant(ops::instant_of(&received_t, zone));
    let store = store_of(run);
    let actor = setting_entity(run, &store, &sender, &received_t)?;
    let mut call: Vec<(&str, J)> = vec![("mapping", J::s(&chosen)), ("action_kind", J::s(kind_name)), ("actor", J::s(&actor))];
    if let Some(path) = mapping.get("number") {
        let v = at(&root, arr(Some(path))).ok_or(X::Rejected("field_missing"))?;
        call.push(("number", J::s(&as_text(v)?)));
    }
    let mut valid = J::s(&utc_text(&received));
    if let Some(vd) = mapping.get("valid") {
        let v = at(&root, arr(vd.get("field"))).ok_or(X::Rejected("field_missing"))?;
        let t = as_time(v, s(vd, "time").unwrap_or(""), zone)?;
        valid = t.as_obj().unwrap()[0].1.clone();
    }
    call.push(("valid", valid));
    let declared = pairs(kind.get("entities"));
    let parts_of_kind = pairs(kind.get("given"));
    let sources = pairs(mapping.get("entities"));
    let parts = pairs(mapping.get("given"));
    for (part, _) in parts {
        if get(parts_of_kind, part).is_none() {
            return problem(format!("{chosen}: {part:?} is not a part of its kind of action"));
        }
    }
    for (e, _) in sources {
        if get(declared, e).is_none() {
            return problem(format!("{chosen}: {e:?} is not an entity of its kind of action"));
        }
    }
    let mut x = Mapper { run, store, m, zone, chosen: chosen.clone(), t_find: received_t, about, made: 0 };
    let mut instances: Vec<(String, Vec<(J, Msg)>)> = declared.iter().map(|(e, _)| (e.clone(), vec![])).collect();
    let empty = obj(vec![]);
    let build = |x: &mut Mapper, instances: &mut Vec<(String, Vec<(J, Msg)>)>, e: &str, context: &Msg, parent: Option<String>| -> RX<()> {
        let d = get(declared, e).unwrap();
        let src = get(sources, e).unwrap_or(&empty);
        let mut one: Vec<(&str, J)> = Vec::new();
        let mut created = false;
        if src.has("about") {
            match &x.about {
                None => return problem(format!("{}: only an answer has an entity the message sent was about", x.chosen)),
                Some(a) => one.push(("id", J::s(a))),
            }
        } else if src.has("find") || src.has("find_or_create") {
            let v = at(context, arr(src.get("field"))).ok_or(X::Rejected("field_missing"))?;
            let by = s(src, "find").or_else(|| s(src, "find_or_create")).unwrap_or("");
            let found = find_entities(x.run, &x.store, s(d, "concept"), by, &as_text(v)?, &x.t_find)?;
            if found.len() > 1 {
                return Err(X::Rejected("several_entities"));
            }
            if let Some(f) = found.first() {
                if s(d, "is") == Some("new") {
                    return problem(format!("{}: {e:?} is always created; it cannot be found", x.chosen));
                }
                one.push(("id", J::s(f)));
            } else if src.has("find") {
                return Err(X::Rejected("entity_not_found"));
            } else {
                if s(d, "is") != Some("existing_or_new") {
                    return problem(format!("{}: the kind of action does not allow {e:?} to be created", x.chosen));
                }
                x.made += 1;
                one.push(("id", J::s(&format!("new_{}", x.made))));
                one.push(("new", J::Bool(true)));
                created = true;
            }
        } else {
            if s(d, "is") != Some("new") {
                return problem(format!("{}: nothing says which {e:?} is meant", x.chosen));
            }
            x.made += 1;
            one.push(("id", J::s(&format!("new_{}", x.made))));
            created = true;
        }
        if let Some(p) = parent {
            one.push(("within", J::s(&p)));
        }
        let mut given: Vec<(String, J)> = Vec::new();
        for (part, psrc) in parts {
            let g = get(parts_of_kind, part).unwrap();
            if s(g, "entity") != Some(e) || (psrc.has("when_new") && !created) {
                continue;
            }
            match x.value_of(part, g, psrc, context)? {
                None => {
                    if is_true(g.get("required")) {
                        return Err(X::Rejected("field_missing"));
                    }
                }
                Some(v) => given.push((part.clone(), v)),
            }
        }
        if created && src.has("find_or_create") {
            let by = s(src, "find_or_create").unwrap_or("");
            if !given.iter().any(|(p, _)| get(parts_of_kind, p).and_then(|g| s(g, "property")) == Some(by)) {
                return problem(format!("{}: the {e} created would not hold the identifier it is found by", x.chosen));
            }
        }
        if !given.is_empty() {
            one.push(("given", J::Obj(given)));
        }
        let slot = instances.iter_mut().find(|(n, _)| n == e).unwrap();
        slot.1.push((obj(one), context.clone()));
        Ok(())
    };
    let members = |x: &Mapper, e: &str, context: &Msg| -> RX<Vec<Msg>> {
        let src = get(sources, e).unwrap_or(&empty);
        if !src.has("each") {
            return problem(format!("{}: {e:?} repeats, and no list of the message gives it", x.chosen));
        }
        match at(context, arr(src.get("each"))) {
            None => Err(X::Rejected("field_missing")),
            Some(Msg::Arr(a)) if a.iter().all(|m| matches!(m, Msg::Obj(_))) => Ok(a.clone()),
            Some(_) => Err(X::Rejected("not_a_value")),
        }
    };
    let mut done: Vec<String> = Vec::new();
    while done.len() < declared.len() {
        let ready: Vec<&String> = declared
            .iter()
            .filter(|(e, d)| {
                !done.contains(e) && (!is_true(d.get("repeats")) || !d.has("within") || done.iter().any(|x| Some(x.as_str()) == s(d, "within")))
            })
            .map(|(e, _)| e)
            .collect();
        if ready.is_empty() {
            return problem(format!("{chosen}: the entities of its kind of action are within each other in a circle"));
        }
        for e in ready {
            let d = get(declared, e).unwrap();
            if !is_true(d.get("repeats")) {
                if get(sources, e).map(|x| x.has("each")).unwrap_or(false) {
                    return problem(format!("{chosen}: {e:?} does not repeat, and is given a list"));
                }
                build(&mut x, &mut instances, e, &root, None)?;
            } else if !d.has("within") {
                for mbr in members(&x, e, &root)? {
                    build(&mut x, &mut instances, e, &mbr, None)?;
                }
            } else {
                let outer = s(d, "within").unwrap();
                let outer_repeats = is_true(get(declared, outer).and_then(|o| o.get("repeats")));
                let outers: Vec<(J, Msg)> = instances.iter().find(|(n, _)| n == outer).map(|(_, v)| v.clone()).unwrap_or_default();
                for (o, context) in outers {
                    for mbr in members(&x, e, &context)? {
                        let p = if outer_repeats { s(&o, "id").map(|i| i.to_string()) } else { None };
                        build(&mut x, &mut instances, e, &mbr, p)?;
                    }
                }
            }
            done.push(e.clone());
        }
    }
    let entities: Vec<(String, J)> =
        instances.into_iter().filter(|(_, v)| !v.is_empty()).map(|(e, v)| (e, J::Arr(v.into_iter().map(|(o, _)| o).collect()))).collect();
    if !entities.is_empty() {
        call.push(("entities", J::Obj(entities)));
    }
    Ok(obj(call))
}

fn matches(mapping: &J, root: &Msg) -> bool {
    for m in arr(mapping.get("match")) {
        match at(root, arr(m.get("field"))) {
            Some(Msg::Str(v)) | Some(Msg::Num(v)) if Some(v.as_str()) == s(m, "equals") => {}
            _ => return false,
        }
    }
    true
}

/// A call in one writing (`mappings.normal`): every instant in UTC, the
/// entities it creates named by their place.
fn normal(call: &J, kind: &J) -> J {
    let mut names: HashMap<String, String> = HashMap::new();
    let mut k = 0;
    let mut entities: Vec<(&String, &J)> = pairs(call.get("entities")).iter().map(|(a, b)| (a, b)).collect();
    entities.sort_by(|a, b| a.0.cmp(b.0));
    for (e, ones) in entities {
        for one in arr(Some(ones)) {
            let new = kind.get("entities").and_then(|x| x.get(e)).and_then(|d| s(d, "is")) == Some("new") || is_true(one.get("new"));
            if new {
                k += 1;
                if let Some(id) = s(one, "id") {
                    names.insert(id.to_string(), format!("*{k}"));
                }
            }
        }
    }
    fn walk(x: &J, names: &HashMap<String, String>) -> J {
        match x {
            J::Obj(p) => {
                if p.len() == 1 && p[0].0 == "instant" {
                    return utc_walk(x);
                }
                J::Obj(
                    p.iter()
                        .map(|(k, v)| {
                            let v = match (k.as_str(), v.as_str()) {
                                ("id" | "within", Some(t)) => J::s(names.get(t).map(|n| n.as_str()).unwrap_or(t)),
                                _ => walk(v, names),
                            };
                            (k.clone(), v)
                        })
                        .collect(),
                )
            }
            J::Arr(a) => J::Arr(a.iter().map(|v| walk(v, names)).collect()),
            other => other.clone(),
        }
    }
    let mut c = call.clone();
    if let (J::Obj(p), Some(v)) = (&mut c, call.get("valid").and_then(|v| v.as_str())) {
        for (key, val) in p.iter_mut() {
            if key == "valid" {
                *val = J::s(&utc_text(v));
            }
        }
    }
    // the canonical writing sorts the keys
    crate::json::parse(&canonical(&walk(&c, &names))).unwrap_or(J::Null)
}

/// An example of the kind `message_in` or `answer`, the message part.
fn message_in<'a>(set: &'a Set<'a>, m: usize, name: &str, c: &'a J) -> (J, bool, Option<bool>) {
    let expected = c.get("result").cloned().unwrap_or(J::Null);
    let got = (|| -> RX<J> {
        let mut run = Run::new(set, m, c)?;
        if c.has("facts") {
            run.load_facts(name, c)?;
        }
        apply(&mut run, m, c)
    })();
    let (neutral, call) = match got {
        Ok(call) => {
            let kind = card(set, m, s(&call, "action_kind").unwrap_or("")).cloned().unwrap_or(J::Null);
            (obj(vec![("call", normal(&call, &kind))]), Some((call, kind)))
        }
        Err(X::Rejected(r)) => (obj(vec![("rejected", J::s(r))]), None),
        Err(X::Problem(p)) => {
            if std::env::var("CORE_DEBUG").is_ok() {
                eprintln!("{name}: {p}");
            }
            (obj(vec![("problem", J::Bool(true))]), None)
        }
        Err(X::Fail(f)) => {
            if std::env::var("CORE_DEBUG").is_ok() {
                eprintln!("{name}: {f:?}");
            }
            (obj(vec![("problem", J::Bool(true))]), None)
        }
    };
    let ok = match (&call, expected.get("call")) {
        (Some((call, kind)), Some(stated)) => normal(call, kind) == normal(stated, kind),
        (None, None) => neutral.get("rejected").and_then(|r| r.as_str()).is_some() && neutral.get("rejected").and_then(|r| r.as_str()) == s(&expected, "rejected"),
        _ => false,
    };
    let mut standard = None;
    if ok && expected.has("call") {
        standard = Some(judged(set, m, name, c));
    }
    (neutral, ok && standard != Some(false), standard)
}

/// The reference calculator's judgement of the call a message becomes, as
/// `mappings.Calculator.judged` asks it: the call stated, written as an
/// example of the kind `call`, checked by the write gate.
fn judged<'a>(set: &'a Set<'a>, m: usize, name: &str, c: &'a J) -> bool {
    let result = c.get("result").unwrap();
    let stated = result.get("call").unwrap();
    let mut call: Vec<(&str, J)> = Vec::new();
    for k in ["action_kind", "actor", "valid", "entities"] {
        if let Some(v) = stated.get(k) {
            call.push((k, v.clone()));
        }
    }
    call.push(("recorded", c.get("message").and_then(|x| x.get("received")).cloned().unwrap_or(J::Null)));
    let expect: Vec<(&str, J)> = if result.has("rejected_by") {
        ["rejected_by", "entity", "at"].iter().filter_map(|k| result.get(k).map(|v| (*k, v.clone()))).collect()
    } else {
        vec![]
    };
    call.push(("result", obj(expect)));
    let mut example = vec![("form", J::s("example")), ("kind", J::s("call")), ("call", obj(call))];
    for k in ["zone", "facts"] {
        if let Some(v) = c.get(k) {
            example.push((k, v.clone()));
        }
    }
    let line = run_call(set, m, name, leak(obj(example)), true);
    line.get("status").and_then(|x| x.as_str()) == Some("ran") && line.get("as_expected").map(|x| x.is_true()).unwrap_or(false)
}

// --- The content of a message sent (mappings.Calculator.sent) -----------------------

fn out_value(v: &Value, what: &str) -> RX<J> {
    Ok(match v {
        Value::Text(t, l) => {
            let mut p = vec![("text", J::s(t))];
            if let Some(l) = l {
                p.push(("lang", J::s(l)));
            }
            obj(p)
        }
        Value::Bool(b) => obj(vec![("yes_no", J::Bool(*b))]),
        Value::Num(x, u) => {
            if !u.dimensionless() {
                return problem(format!("{what}: a number with a unit is not sent; the rule divides by the unit"));
            }
            if !terminates(x) {
                return problem(format!("{what}: a number that does not terminate"));
            }
            number_value(x, None)
        }
        Value::Instant(i) => obj(vec![("instant", J::s(&utc_iso(i.us - i.us.rem_euclid(1_000_000))))]),
        Value::Date(d) => obj(vec![("date", J::s(&d.iso()))]),
        _ => return problem(format!("{what}: a {} cannot be a field of a message", v.type_name())),
    })
}

struct Sender<'e, 'a> {
    ev: &'e Ev<'a>,
    t: Value,
    module: usize,
}

impl<'e, 'a> Sender<'e, 'a> {
    fn read(&self, e: &Rc<str>, property: &str) -> RX<Value> {
        match self.ev.read_property(e, property, None, &self.t, self.module, true) {
            Err(Fail::NC(k, d)) => problem(format!("{property} is not computable: {k} {d}")),
            other => Ok(other?),
        }
    }

    fn fields(&self, declared: Option<&J>, e: &Rc<str>) -> RX<J> {
        let mut out = Vec::new();
        for (key, f) in pairs(declared) {
            if let Some(v) = f.get("value") {
                out.push((key.clone(), utc_walk(v)));
            } else if let Some(p) = s(f, "property") {
                let v = self.read(e, p)?;
                if !v.is_empty() {
                    out.push((key.clone(), out_value(&v, key)?));
                }
            } else if let Some(p) = s(f, "each") {
                let v = self.read(e, p)?;
                let (ones, ordered): (Vec<Value>, bool) = match &v {
                    Value::Empty => (vec![], false),
                    Value::Coll(m, o) => (m.to_vec(), *o),
                    other => (vec![other.clone()], false),
                };
                let mut listed = Vec::new();
                for one in &ones {
                    match one {
                        Value::Entity(x) => listed.push(self.fields(f.get("fields"), x)?),
                        _ => return problem(format!("{key}: 'each' names a property that gives entities")),
                    }
                }
                out.push((key.clone(), if ordered || listed.len() < 2 { J::Arr(listed) } else { obj(vec![(BAG, J::Arr(listed))]) }));
            } else {
                out.push((key.clone(), obj(vec![("fields", self.fields(f.get("fields"), e)?)])));
            }
        }
        Ok(J::Obj(out))
    }
}

/// The recipient, the address, and the content of a message, computed at the
/// time of the decision to send.
fn sent(run: &mut Run, c: &J) -> RX<J> {
    let set = run.set;
    let send = c.get("send").cloned().unwrap_or(J::Null);
    let mapping = match card(set, run.module, s(&send, "mapping").unwrap_or("")) {
        Some(mp) if form(mp) == "outgoing_mapping" => mp,
        _ => return problem("no outgoing mapping"),
    };
    let about = s(&send, "about").unwrap_or("");
    let entity = match run.entities.get(about) {
        Some(e) => e.clone(),
        None => return problem(format!("no such entity: {about}")),
    };
    let at = run.to_instant(s(&send, "at").unwrap_or(""))?;
    let t = Value::Instant(at);
    let store = store_of(run);
    let of = s(mapping, "concept").and_then(|x| concept_address(set, run.module, x));
    let fits = match &of {
        Some(a) => in_force(run, &store, &entity, "type", &parse_time(s(&send, "at").unwrap_or(""))?)?.iter().any(|v| below(set, v, a)),
        None => false,
    };
    if !fits {
        return problem(format!("{about} is not a {} at the time of the decision", s(mapping, "concept").unwrap_or("")));
    }
    let ev = Ev::new(set, &store, at);
    let x = Sender { ev: &ev, t, module: run.module };
    let mut result = Vec::new();
    let d = mapping.get("destination").cloned().unwrap_or(J::Null);
    if let Some(r) = s(&d, "recipient") {
        match x.read(&entity, r)? {
            Value::Entity(id) => result.push(("recipient", J::s(&id))),
            _ => return problem("the recipient is not an entity"),
        }
    }
    if let Some(sys) = s(&d, "system") {
        result.push(("system", J::s(&setting_entity(run, &store, sys, &parse_time(s(&send, "at").unwrap_or(""))?)?)));
    }
    if let Some(a) = s(&d, "address") {
        result.push(("address", out_value(&x.read(&entity, a)?, "the address")?));
    }
    result.push(("fields", x.fields(mapping.get("fields"), &entity)?));
    Ok(obj(result))
}

/// The mark of a group from a collection with no order, inside the core.
const BAG: &str = "\u{1}bag";

/// A group with no order, sorted: the neutral writing.
fn unbag(x: &J) -> J {
    match x {
        J::Obj(p) if p.len() == 1 && p[0].0 == BAG => sorted_bag(arr(Some(&p[0].1)).iter().map(unbag).collect()),
        J::Obj(p) => J::Obj(p.iter().map(|(k, v)| (k.clone(), unbag(v))).collect()),
        J::Arr(a) => J::Arr(a.iter().map(unbag).collect()),
        o => o.clone(),
    }
}

fn sent_neutral(r: &RX<J>) -> J {
    match r {
        Ok(j) => unbag(j),
        Err(X::Problem(_)) | Err(X::Rejected(_)) => obj(vec![("problem", J::Bool(true))]),
        Err(X::Fail(_)) => obj(vec![("error", J::Bool(true))]),
    }
}

/// `mappings.Calculator.message_out`: the content an example states is the
/// content computed.
fn message_out_ok(c: &J, got: &RX<J>) -> bool {
    let stated = c.get("result").cloned().unwrap_or(J::Null);
    let got = match got {
        Ok(g) => g,
        Err(_) => return false,
    };
    if s(c, "kind") == Some("answer") && !["fields", "recipient", "system", "address"].iter().any(|k| stated.has(k)) {
        return true;
    }
    for part in ["recipient", "system", "address", "fields"] {
        match (got.get(part), stated.get(part)) {
            (Some(g), Some(st)) => {
                if !bag_equal(g, st) {
                    return false;
                }
            }
            (Some(_), None) | (None, Some(_)) => return false,
            (None, None) => {}
        }
    }
    true
}

/// Equal, where a group from a collection with no order is compared without
/// its order (`mappings.bag_equal`).
fn bag_equal(got: &J, stated: &J) -> bool {
    match got {
        J::Obj(p) if p.len() == 1 && p[0].0 == BAG => {
            let members = arr(Some(&p[0].1));
            let mut left: Vec<&J> = match stated {
                J::Arr(a) if a.len() == members.len() => a.iter().collect(),
                _ => return false,
            };
            for mbr in members {
                match left.iter().position(|e| bag_equal(mbr, e)) {
                    Some(i) => {
                        left.remove(i);
                    }
                    None => return false,
                }
            }
            true
        }
        J::Arr(a) => match stated {
            J::Arr(b) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| bag_equal(x, y)),
            _ => false,
        },
        J::Obj(p) => {
            let q = match stated.as_obj() {
                Some(q) => q,
                None => return false,
            };
            if p.len() == 1 && p[0].0 == "instant" && q.len() == 1 && q[0].0 == "instant" {
                return utc_text(p[0].1.as_str().unwrap_or("")) == utc_text(q[0].1.as_str().unwrap_or(""));
            }
            let a: BTreeSet<&String> = p.iter().map(|(k, _)| k).collect();
            let b: BTreeSet<&String> = q.iter().map(|(k, _)| k).collect();
            a == b && p.iter().all(|(k, v)| bag_equal(v, get(q, k).unwrap()))
        }
        other => canonical(other) == canonical(stated),
    }
}

// --- Read rules (read_rules.Reading) ------------------------------------------------

#[derive(Clone)]
struct Opening {
    name: String,
    module: usize,
    closes: bool,
    concept: String,
    properties: Option<Vec<String>>,
    expr: &'static J,
}

fn property_address(set: &Set, m: usize, name: &str) -> RX<String> {
    let at = set.find(m, name, Want::Any).map_err(|e| X::Problem(format!("{e:?}")))?;
    let k = &set.pool.item(at).kind;
    if *k == Kind::Property || *k == Kind::Rule("computed".into()) {
        Ok(set.pool.address(at))
    } else {
        problem(format!("{name} is not a property or a computed property"))
    }
}

fn opening(set: &Set, m: usize, name: &str, c: &J, own: bool) -> RX<Opening> {
    let applies = c.get("applies_to").cloned().unwrap_or(J::Null);
    if !applies.has("concept") || !c.has("condition") {
        return problem(format!("{name}: a read rule names its concept and has a condition"));
    }
    if c.has("closes") && !own {
        return problem(format!("{name}: only a module of the organisation closes"));
    }
    let concept = concept_address(set, m, s(&applies, "concept").unwrap_or("")).ok_or_else(|| X::Problem(format!("{name}: no such concept")))?;
    let properties = match applies.get("properties") {
        Some(ps) => Some(arr(Some(ps)).iter().map(|p| property_address(set, m, p.as_str().unwrap_or(""))).collect::<RX<Vec<_>>>()?),
        None => None,
    };
    Ok(Opening { name: name.to_string(), module: m, closes: c.has("closes"), concept, properties, expr: formula(c.get("condition").unwrap())? })
}

fn names<'a>(list: Vec<(&str, Value)>) -> Rc<HashMap<String, Slot<'a>>> {
    Rc::new(list.into_iter().map(|(k, v)| (k.to_string(), Slot::V(v))).collect())
}

/// The read gate's stand-in: the rules of the read rule (format.md, rules 1 –
/// 9), for a reader, or for an agent's fence.
struct Judge<'a> {
    set: &'a Set<'a>,
    store: Store,
}

impl<'a> Judge<'a> {
    /// yes, no, or None where the condition is empty or not computable.
    fn holds(&self, rule: &Opening, entity: &Rc<str>, names: &Rc<HashMap<String, Slot<'a>>>, now: Instant) -> RX<Option<bool>> {
        let ev = Ev::new(self.set, &self.store, now);
        let env = Env { t: Value::Instant(now), module: rule.module, this: Some(Value::Entity(entity.clone())), names: names.clone(), rule: None };
        match ev.evaluate(rule.expr, &env) {
            Err(Fail::NC(..)) => Ok(None),
            Err(Fail::Notation(e)) => problem(format!("{}: {e}", rule.name)),
            Err(e) => Err(X::Fail(e)),
            Ok(Value::Empty) => Ok(None),
            Ok(Value::Bool(b)) => Ok(Some(b)),
            Ok(_) => problem(format!("{}: the condition gives no yes or no", rule.name)),
        }
    }

    fn personal(&self, address: &str, of_module: Option<&str>) -> RX<bool> {
        let (module, name) = address.rsplit_once('/').unwrap_or(("", address));
        if let Some(only) = of_module {
            if module != only {
                return Ok(false);
            }
        }
        for &m in &self.set.installed {
            let md = &self.set.pool.modules[m];
            if md.address == module {
                if let Some(it) = md.item(name) {
                    let c = &it.card;
                    if form(c) == "property" && !matches!(c.get("personal"), Some(J::Bool(_))) {
                        return problem(format!("{address}: the card does not say whether it is personal data (CONCEPT-20)"));
                    }
                    return Ok(matches!(c.get("personal"), Some(J::Bool(true))));
                }
            }
        }
        problem(format!("{address} is not of this set"))
    }

    fn knows(&self, m: usize, address: &str) -> bool {
        let module = address.rsplit_once('/').map(|x| x.0).unwrap_or("");
        self.set.pool.installed(m).map(|ms| ms.iter().any(|&x| self.set.pool.modules[x].address == module)).unwrap_or(false)
    }

    /// Visible or closed, and why. `w`: judged for an agent
    /// (`workflows.Fences.judge`), whose module is named, else for a reader
    /// (`read_rules.Reading.judge`); `fence`: the rules are the agent's fence.
    #[allow(clippy::too_many_arguments)]
    fn judge(&self, rules: &[Opening], names: &Rc<HashMap<String, Slot<'a>>>, now: Instant, entity: &Rc<str>, prop: Option<&str>, t: Instant, r: Instant, w: Option<&str>, fence: bool) -> RX<(bool, &'static str)> {
        let ev = Ev::new(self.set, &self.store, r);
        let mut applies = Vec::new();
        for rule in rules {
            if ev.is_a(Some(entity), &rule.concept, &Value::Instant(t))? {
                applies.push(rule);
            }
        }
        let workflow = w.is_some();
        let yes = |rule: &Opening| -> RX<bool> { Ok(self.holds(rule, entity, names, now)? == Some(true)) };
        let closes = |rule: &Opening| -> RX<bool> {
            let h = self.holds(rule, entity, names, now)?;
            Ok(h == Some(true) || (h.is_none() && !fault(20)))
        };
        let whole: Vec<&&Opening> = applies.iter().filter(|r| r.properties.is_none()).collect();
        let mut there = false;
        for rule in whole.iter().filter(|r| !r.closes) {
            if yes(rule)? {
                there = true;
                break;
            }
        }
        if fence && !there && !fault(25) {
            for rule in applies.iter().filter(|r| r.properties.is_some()) {
                if yes(rule)? {
                    there = true;
                    break;
                }
            }
        }
        let mut hidden = false;
        for rule in whole.iter().filter(|r| r.closes) {
            if closes(rule)? {
                hidden = true;
                break;
            }
        }
        let prop = match prop {
            None => {
                if !there {
                    return Ok((false, "no rule opens the entity"));
                }
                return Ok(if hidden { (false, if workflow { "closed" } else { "the organisation closes the entity" }) } else { (true, "open") });
            }
            Some(p) => p,
        };
        if workflow {
            if hidden || !there {
                return Ok((false, "the entity is not there"));
            }
        } else {
            if hidden {
                return Ok((false, "the organisation closes the entity"));
            }
            if !there && !fault(21) {
                return Ok((false, "the entity is not there for the reader"));
            }
        }
        let personal = self.personal(prop, w)?;
        let covers = |rule: &Opening| -> bool {
            match &rule.properties {
                Some(ps) => ps.iter().any(|p| p == prop),
                None => (!personal || fault(28)) && self.knows(rule.module, prop),
            }
        };
        let mut opened = false;
        for rule in applies.iter().filter(|r| !r.closes && covers(r)) {
            if yes(rule)? {
                opened = true;
                break;
            }
        }
        if !opened {
            return Ok((false, "no rule opens the property"));
        }
        for rule in applies.iter().filter(|r| r.closes && r.properties.is_some() && covers(r)) {
            if closes(rule)? {
                return Ok((false, if workflow { "closed" } else { "the organisation closes the property" }));
            }
        }
        Ok((true, "open"))
    }
}

/// The read rules of the modules installed for an example.
fn read_rules(set: &Set, only: Option<usize>, check_own: bool) -> RX<Vec<Opening>> {
    let mut rules = Vec::new();
    for &m in &set.installed {
        if only.map(|o| o != m).unwrap_or(false) {
            continue;
        }
        let own = !check_own || OWN.contains(&set.pool.modules[m].address.as_str());
        for it in cards(set, m) {
            if form(&it.card) == "read_rule" {
                rules.push(opening(set, m, &format!("{}/{}", set.pool.modules[m].address, it.name), &it.card, own)?);
            }
        }
    }
    Ok(rules)
}

fn has_read_rules(set: &Set) -> bool {
    set.installed.iter().any(|&m| cards(set, m).iter().any(|i| form(&i.card) == "read_rule"))
}

fn outcome(visible: bool, why: &str) -> J {
    obj(vec![("visible", J::Bool(visible)), ("why", J::s(why))])
}

/// An example of the kind `sees`.
fn sees<'a>(set: &'a Set<'a>, m: usize, name: &str, c: &'a J, only_own: bool) -> RX<(Vec<J>, bool)> {
    let mut run = Run::new(set, m, c)?;
    run.load_facts(name, c)?;
    let rules = read_rules(set, if only_own { Some(m) } else { None }, true)?;
    let judge = Judge { set, store: store_of(&run) };
    if !c.has("reader") || !c.has("read_at") {
        return problem("an example of the kind 'sees' names its reader and the time of reading");
    }
    let reader = run.entities.get(s(c, "reader").unwrap()).cloned().unwrap_or_else(|| Rc::from(s(c, "reader").unwrap()));
    let now = run.to_instant(s(c, "read_at").unwrap())?;
    let mut out = Vec::new();
    let mut ok = true;
    for q in arr(c.get("questions")) {
        if !["entity", "T", "R", "result"].iter().all(|k| q.has(k)) {
            out.push(obj(vec![("problem", J::Bool(true))]));
            ok = false;
            continue;
        }
        let t = run.to_instant(s(q, "T").unwrap())?;
        let r = run.to_instant(s(q, "R").unwrap())?;
        if r.us > now.us {
            out.push(obj(vec![("problem", J::Bool(true))]));
            ok = false;
            continue;
        }
        let entity = match run.entities.get(s(q, "entity").unwrap()) {
            Some(e) => e.clone(),
            None => return problem(format!("no such entity: {}", s(q, "entity").unwrap())),
        };
        let prop = match s(q, "property") {
            Some(p) => Some(property_address(set, m, p)?),
            None => None,
        };
        let ns = names(vec![("reader", Value::Entity(reader.clone())), ("question_time", Value::Instant(t))]);
        let (visible, why) = judge.judge(&rules, &ns, now, &entity, prop.as_deref(), t, r, None, false)?;
        ok &= visible == q.get("result").map(|x| x.has("visible")).unwrap_or(false);
        out.push(outcome(visible, why));
    }
    Ok((out, ok))
}

/// The fields of a message closed to the one who receives it.
fn closed_parts<'a>(set: &'a Set<'a>, run: &Run<'a>, judge: &Judge<'a>, rules: &[Opening], mapping: &J, about: &Rc<str>, reader: &Rc<str>, now: Instant) -> RX<Vec<J>> {
    let ev = Ev::new(set, &judge.store, now);
    let mut closed: Vec<J> = Vec::new();
    let ns = names(vec![("reader", Value::Entity(reader.clone())), ("question_time", Value::Instant(now))]);
    #[allow(clippy::too_many_arguments)]
    fn walk<'a>(set: &'a Set<'a>, run: &Run<'a>, judge: &Judge<'a>, rules: &[Opening], ev: &Ev<'a>, ns: &Rc<HashMap<String, Slot<'a>>>, fields: Option<&J>, e: &Rc<str>, path: Vec<J>, now: Instant, closed: &mut Vec<J>) -> RX<()> {
        let mut note = |p: &Vec<J>, closed: &mut Vec<J>| {
            let j = J::Arr(p.clone());
            if !closed.iter().any(|c| canonical(c) == canonical(&j)) {
                closed.push(j);
            }
        };
        for (key, f) in pairs(fields) {
            let mut here = path.clone();
            here.push(J::s(key));
            if let Some(p) = s(f, "property") {
                let a = property_address(set, run.module, p)?;
                if !judge.judge(rules, ns, now, e, Some(&a), now, now, None, false)?.0 {
                    note(&here, closed);
                }
            } else if let Some(p) = s(f, "each") {
                let a = property_address(set, run.module, p)?;
                if !judge.judge(rules, ns, now, e, Some(&a), now, now, None, false)?.0 {
                    note(&here, closed);
                    continue;
                }
                let v = ev.read_property(e, p, None, &Value::Instant(now), run.module, true)?;
                let members = match v {
                    Value::Empty => vec![],
                    Value::Coll(m, _) => m.to_vec(),
                    other => vec![other],
                };
                for mbr in members {
                    let id = match &mbr {
                        Value::Entity(x) => x.clone(),
                        _ => continue,
                    };
                    if !judge.judge(rules, ns, now, &id, None, now, now, None, false)?.0 {
                        if !fault(30) {
                            note(&here, closed);
                        }
                    } else {
                        walk(set, run, judge, rules, ev, ns, f.get("fields"), &id, here.clone(), now, closed)?;
                    }
                }
            } else if f.has("fields") {
                walk(set, run, judge, rules, ev, ns, f.get("fields"), e, here, now, closed)?;
            }
        }
        Ok(())
    }
    walk(set, run, judge, rules, &ev, &ns, mapping.get("fields"), about, vec![], now, &mut closed)?;
    Ok(closed)
}

/// A message out in a set with read rules (`read_rules.Reading.message`).
fn message_read<'a>(set: &'a Set<'a>, m: usize, name: &str, c: &'a J) -> RX<(J, J, bool)> {
    let mut run = Run::new(set, m, c)?;
    run.load_facts(name, c)?;
    let got = sent(&mut run, c);
    let neutral = sent_neutral(&got);
    let s_ok = match &got {
        Ok(g) => g.clone(),
        Err(_) => return Ok((neutral, J::Null, false)),
    };
    let to = s(&s_ok, "recipient").or_else(|| s(&s_ok, "system")).map(|x| x.to_string());
    let to = match to {
        Some(t) => t,
        None => return Ok((neutral, J::Null, false)),
    };
    let rules = read_rules(set, None, true)?;
    let judge = Judge { set, store: store_of(&run) };
    let send = c.get("send").unwrap();
    let mapping = card(set, m, s(send, "mapping").unwrap_or("")).unwrap();
    let now = run.to_instant(s(send, "at").unwrap_or(""))?;
    let about = run.entities.get(s(send, "about").unwrap_or("")).cloned().ok_or_else(|| X::Problem("no such entity".into()))?;
    let reader = run.entities.get(&to).cloned().ok_or_else(|| X::Problem(format!("no such entity: {to}")))?;
    let closed = closed_parts(set, &run, &judge, &rules, mapping, &about, &reader, now)?;
    let stated = c.get("result").cloned().unwrap_or(J::Null);
    let ok = if closed.is_empty() {
        !stated.has("closed") && message_out_ok(c, &got)
    } else {
        let mut a: Vec<String> = arr(stated.get("closed")).iter().map(canonical).collect();
        let mut b: Vec<String> = closed.iter().map(canonical).collect();
        a.sort();
        b.sort();
        a == b && ["recipient", "system"].iter().all(|p| stated.get(p).map(canonical) == s_ok.get(p).map(canonical))
    };
    Ok((neutral, J::Arr(closed), ok))
}

// --- Agent workflows (workflows.Fences) ---------------------------------------------

struct Done {
    task: String,
    at: Instant,
    kind: String,
    direct: bool,
    value: Option<Value>,
}

struct Fences<'r, 'a> {
    set: &'a Set<'a>,
    m: usize,
    c: &'a J,
    run: &'r mut Run<'a>,
    read_rules: Vec<Opening>,
    fences: HashMap<String, Vec<Opening>>,
    done: Vec<Done>,
}

fn own_settings(w: &J) -> BTreeSet<String> {
    let mut own = BTreeSet::new();
    for (_, v) in pairs(w.get("limits")) {
        if let Some(x) = v.as_str() {
            own.insert(x.to_string());
        }
    }
    if let Some(l) = w.get("limits").and_then(|l| l.get("actions_per_period")).and_then(|p| s(p, "limit")) {
        own.insert(l.to_string());
    }
    for (_, names) in pairs(w.get("limits").and_then(|l| l.get("only_for"))) {
        for (_, v) in pairs(Some(names)) {
            if let Some(x) = v.as_str() {
                own.insert(x.to_string());
            }
        }
    }
    if let Some(r) = s(w, "responsible") {
        own.insert(r.to_string());
    }
    own
}

/// The day, ISO week, or month an instant falls in, in the zone.
fn window(at: Instant, zone: i64, kind: &str) -> (i64, i64, i64) {
    let z = if fault(22) { 0 } else { zone };
    let local = at.us + z as i128 * 60_000_000;
    let days = local.div_euclid(86_400_000_000) as i64;
    let d = civil_from_days(days);
    match kind {
        "day" => (d.y, d.m, d.d),
        "week" => {
            let weekday = (days + 3).rem_euclid(7) + 1; // 1970-01-01 was a Thursday
            let thursday = days - weekday + 4;
            let ty = civil_from_days(thursday).y;
            let jan1 = days_from_civil(ty, 1, 1);
            (ty, (thursday - jan1) / 7 + 1, 0)
        }
        _ => (d.y, d.m, 0),
    }
}

impl<'r, 'a> Fences<'r, 'a> {
    fn task(&self, name: &str) -> RX<&'a J> {
        self.c.get("tasks").and_then(|t| t.get(name)).ok_or_else(|| X::Problem(format!("no such task: {name}")))
    }

    fn workflow(&self, task: &J) -> RX<&'a J> {
        let name = s(task, "workflow").unwrap_or("");
        match card(self.set, self.m, name) {
            Some(w) if form(w) == "agent_workflow" => Ok(w),
            _ => problem(format!("no such workflow: {name}")),
        }
    }

    fn entity(&self, name: &str) -> RX<Rc<str>> {
        self.run.entities.get(name).cloned().ok_or_else(|| X::Problem(format!("no such entity: {name}")))
    }

    /// A setting: read on the entity that carries it, else its default.
    fn setting(&mut self, name: &str, at: Instant) -> RX<Value> {
        let c = match card(self.set, self.m, name) {
            Some(c) if form(c) == "property" && is_true(c.get("setting")) => c,
            _ => return problem(format!("{name} is not a setting")),
        };
        let prop = self.set.find(self.m, name, Want::Any)?;
        let store = store_of(self.run);
        let ev = Ev::new(self.set, &store, at);
        for e in store.entities() {
            let v = ev.property_value(&e, prop, &Value::Instant(at))?;
            let empty = match &v {
                Value::Empty => true,
                Value::Coll(m, _) => m.is_empty(),
                _ => false,
            };
            if !empty {
                return Ok(v);
            }
        }
        match c.get("default") {
            Some(d) => Ok(self.run.parse_value(d, prop)?),
            None => Ok(Value::Empty),
        }
    }

    fn alive(&mut self, task: &J, at: Instant) -> RX<bool> {
        let started = self.run.to_instant(s(task, "started").unwrap_or(""))?;
        if at.us < started.us {
            return Ok(false);
        }
        let w = self.workflow(task)?;
        let name = match w.get("limits").and_then(|l| s(l, "task_life")) {
            Some(n) => n,
            None => return Ok(true),
        };
        let life = match self.setting(name, at)? {
            Value::Num(x, u) => (x, u),
            _ => return Ok(false),
        };
        let end = ops::instant_of(&ops::shift(&Value::Instant(started), &life, 1)?, self.run.zone);
        Ok(if fault(23) { at.us <= end.us } else { at.us < end.us })
    }

    fn subject(&self, task: &J) -> RX<Rc<HashMap<String, Slot<'a>>>> {
        let mut members = Vec::new();
        for e in arr(task.get("subject")) {
            members.push(Value::Entity(self.entity(e.as_str().unwrap_or(""))?));
        }
        let key = match task.get("key").and_then(|k| s(k, "entity")) {
            Some(e) => Value::Entity(self.entity(e)?),
            None => Value::Empty,
        };
        Ok(names(vec![("subject", Value::Coll(Rc::new(members), false)), ("subject_key", key)]))
    }

    fn judge(&self) -> Judge<'a> {
        Judge { set: self.set, store: store_of(self.run) }
    }

    fn read(&mut self, attempt: &'a J) -> RX<(J, bool)> {
        let task = self.task(s(attempt, "task").unwrap_or(""))?;
        let q = attempt.get("question").unwrap();
        let now = self.run.to_instant(s(attempt, "read_at").unwrap_or(""))?;
        let t = self.run.to_instant(s(q, "T").unwrap_or(""))?;
        let r = self.run.to_instant(s(q, "R").unwrap_or(""))?;
        if r.us > now.us {
            return Ok((obj(vec![("problem", J::Bool(true))]), false));
        }
        let entity = self.run.entities.get(s(q, "entity").unwrap_or("")).cloned();
        let prop = match s(q, "property") {
            Some(p) => Some(property_address(self.set, self.m, p)?),
            None => None,
        };
        let own = self.set.pool.modules[self.m].address.clone();
        let (visible, why): (bool, String) = match entity {
            None => (false, "the entity does not exist".into()),
            Some(e) => {
                if !self.alive(task, now)? {
                    (false, "the task is not alive".into())
                } else {
                    let mut v = (true, "open".to_string());
                    let judge = self.judge();
                    if let Some(p) = s(task, "on_behalf_of") {
                        let ns = names(vec![("reader", Value::Entity(self.entity(p)?)), ("question_time", Value::Instant(t))]);
                        let (a, b) = judge.judge(&self.read_rules, &ns, now, &e, prop.as_deref(), t, r, Some(&own), false)?;
                        v = (a, format!("the person: {b}"));
                    }
                    if v.0 {
                        let ns = self.subject(task)?;
                        let fence = self.fences.get(s(task, "workflow").unwrap_or("")).cloned().unwrap_or_default();
                        let (a, b) = judge.judge(&fence, &ns, now, &e, prop.as_deref(), t, r, Some(&own), true)?;
                        v = (a, format!("the fence: {b}"));
                    }
                    v
                }
            }
        };
        let ok = visible == q.get("result").map(|x| x.has("visible")).unwrap_or(false);
        Ok((obj(vec![("visible", J::Bool(visible)), ("why", J::s(&why))]), ok))
    }

    fn within(&self, value: Option<Value>, limit: Value) -> bool {
        let v = match value {
            Some(v) if !limit.is_empty() => v,
            _ => return false,
        };
        ops::compare("at_most", v, limit, self.run.zone, &self.set.ordered).unwrap_or(false)
    }

    fn call(&mut self, attempt: &'a J) -> RX<(J, bool)> {
        let task_name = s(attempt, "task").unwrap_or("").to_string();
        let task = self.task(&task_name)?;
        let w = self.workflow(task)?;
        let call = attempt.get("call").unwrap();
        let kind_name = s(call, "action_kind").unwrap_or("").to_string();
        let kind = match card(self.set, self.m, &kind_name) {
            Some(k) if form(k) == "action_kind" => k,
            _ => return problem(format!("no such kind of action: {kind_name}")),
        };
        let at = self.run.to_instant(s(call, "recorded").unwrap_or(""))?;
        let (_, stored, wrong) = expand(self.run, kind, call)?;
        if !wrong.is_empty() {
            return problem(format!("the call does not fit its kind of action: {}", wrong.join("; ")));
        }
        let propose = is_true(attempt.get("propose"));
        let may = w.get("may_do").cloned().unwrap_or(J::Null);
        let limits = w.get("limits").cloned().unwrap_or(J::Null);
        let mut refused: Vec<&str> = Vec::new();
        match may.get(&kind_name) {
            None => refused.push("not_in_may_do"),
            Some(k) => {
                if !propose && !is_true(k.get("direct")) {
                    refused.push("proposal_only");
                }
            }
        }
        for (part, g) in pairs(kind.get("given")) {
            if s(g, "which_property") != Some("setting") {
                continue;
            }
            for (_, ones) in pairs(call.get("entities")) {
                for one in arr(Some(ones)) {
                    let named = match one.get("given").and_then(|x| x.get(part)).and_then(|x| s(x, "property")) {
                        Some(n) => n,
                        None => continue,
                    };
                    if own_settings(w).contains(named) {
                        refused.push("own_setting");
                    } else if let Some(k) = may.get(&kind_name) {
                        if !arr(k.get("settings")).iter().any(|x| x.as_str() == Some(named)) {
                            refused.push("setting_not_named");
                        }
                    }
                }
            }
        }
        if !self.alive(task, at)? {
            refused.push("task_life");
        }
        if let Some(l) = s(&limits, "actions_per_task") {
            let n = self.done.iter().filter(|d| d.task == task_name && (d.direct || !fault(29))).count() as i64;
            let limit = self.setting(l, at)?;
            if !self.within(Some(Value::num(q(n + 1))), limit) {
                refused.push("actions_per_task");
            }
        }
        if let Some(p) = limits.get("actions_per_period") {
            let wk = s(p, "window").unwrap_or("day");
            let here = window(at, self.run.zone, wk);
            let wf = s(task, "workflow").unwrap_or("");
            let mut n = 0;
            for d in &self.done {
                if s(self.task(&d.task)?, "workflow") == Some(wf) && window(d.at, self.run.zone, wk) == here && (d.direct || !fault(29)) {
                    n += 1;
                }
            }
            let limit = self.setting(s(p, "limit").unwrap_or(""), at)?;
            if !self.within(Some(Value::num(q(n + 1))), limit) {
                refused.push("actions_per_period");
            }
        }
        let actor = self.run.entity_named(s(call, "actor").unwrap_or(""))?;
        self.run.actions.push(Action { recorded: at, actor: actor.clone(), approver: None });
        let index = self.run.actions.len() - 1;
        let n_before = self.run.facts.len();
        push_facts(self.run, &stored, at, index)?;
        let direct = !propose;
        let mut value = None;
        if direct {
            if let Some(only) = limits.get("only_for").and_then(|o| o.get(&kind_name)) {
                for (entity_name, setting) in pairs(Some(only)) {
                    let allowed = self.setting(setting.as_str().unwrap_or(""), at)?;
                    let members: Vec<Value> = match allowed {
                        Value::Coll(m, _) => m.to_vec(),
                        Value::Empty => vec![],
                        other => vec![other],
                    };
                    for one in arr(call.get("entities").and_then(|x| x.get(entity_name))) {
                        let e = self.run.entity_named(s(one, "id").unwrap_or(""))?;
                        if !members.iter().any(|m| matches!(m, Value::Entity(x) if *x == e)) {
                            refused.push("only_for");
                        }
                    }
                }
            }
            if let Some(of) = limits.get("value_of").and_then(|v| v.get(&kind_name)) {
                let ids: Vec<&str> = arr(call.get("entities").and_then(|x| x.get(s(of, "entity").unwrap_or("")))).iter().filter_map(|o| s(o, "id")).collect();
                if ids.len() != 1 {
                    self.undo(n_before);
                    return problem(format!("the value of {kind_name} is about {}, given {} times", s(of, "entity").unwrap_or(""), ids.len()));
                }
                let e = self.run.entity_named(ids[0])?;
                let store = store_of(self.run);
                let ev = Ev::new(self.set, &store, at);
                value = match ev.read_property(&e, s(of, "property").unwrap_or(""), None, &Value::Instant(at), self.m, true) {
                    Err(Fail::NC(..)) => None,
                    other => Some(other?),
                };
                if let Some(l) = s(&limits, "value_per_action") {
                    let limit = self.setting(l, at)?;
                    if !self.within(value.clone(), limit) {
                        refused.push("value_per_action");
                    }
                }
                if let Some(l) = s(&limits, "total_per_task") {
                    let has_value_of = |k: &str| limits.get("value_of").map(|v| v.has(k)).unwrap_or(false);
                    let earlier: Vec<Option<Value>> =
                        self.done.iter().filter(|d| d.task == task_name && d.direct && has_value_of(&d.kind)).map(|d| d.value.clone()).collect();
                    let total = if value.is_none() || earlier.iter().any(|x| x.is_none()) {
                        None
                    } else {
                        let mut all: Vec<Value> = earlier.into_iter().map(|x| x.unwrap()).collect();
                        all.push(value.clone().unwrap());
                        ops::sum_values(all).ok()
                    };
                    let limit = self.setting(l, at)?;
                    if !self.within(total, limit) {
                        refused.push("total_per_task");
                    }
                }
            }
        }
        refused.sort();
        refused.dedup();
        let got = if !refused.is_empty() {
            self.undo(n_before);
            obj(vec![("refused", J::Arr(refused.iter().map(|r| J::s(r)).collect()))])
        } else if propose {
            self.undo(n_before);
            self.done.push(Done { task: task_name.clone(), at, kind: kind_name.clone(), direct: false, value: None });
            obj(vec![("proposal", J::Bool(true))])
        } else {
            let before = Store::new(self.run.facts[..n_before].to_vec(), self.run.actions.clone(), self.run.zone);
            let after = store_of(self.run);
            let action = self.run.actions[index].clone();
            let parts = ActionParts { actor: Value::Entity(actor), approver: Value::Empty, kind: Value::Empty, task: Value::Empty, on_behalf_of: Value::Empty };
            let rejections = check(self.set, &before, &after, n_before, &action, parts)?;
            if !rejections.is_empty() {
                return problem("the reference calculator rejects the action");
            }
            self.done.push(Done { task: task_name.clone(), at, kind: kind_name.clone(), direct: true, value });
            obj(vec![("direct", J::Bool(true))])
        };
        let stated = call.get("result").cloned().unwrap_or(J::Null);
        let stated = match stated.get("refused") {
            Some(r) => {
                let mut v: Vec<String> = arr(Some(r)).iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
                v.sort();
                obj(vec![("refused", J::Arr(v.iter().map(|x| J::s(x)).collect()))])
            }
            None => stated,
        };
        let ok = canonical(&got) == canonical(&stated);
        Ok((got, ok))
    }

    /// An action not recorded: its facts are not kept.
    fn undo(&mut self, n_before: usize) {
        self.run.facts.truncate(n_before);
        self.run.written.truncate(n_before);
    }

    /// W5: the subject a reaction hands over.
    fn handed_over(&mut self) -> RX<Vec<String>> {
        let mut found = Vec::new();
        let mut reactions: HashMap<String, (String, &'a J)> = HashMap::new();
        for it in cards(self.set, self.m) {
            if form(&it.card) == "reaction" {
                if let Some(w) = it.card.get("consequence").and_then(|c| s(c, "workflow")) {
                    reactions.insert(w.to_string(), (it.name.clone(), &it.card));
                }
            }
        }
        for (name, task) in pairs(self.c.get("tasks")) {
            let wf = s(task, "workflow").unwrap_or("");
            if !reactions.contains_key(wf) || task.has("on_behalf_of") {
                continue;
            }
            let (rname, reaction) = reactions[wf].clone();
            let at = self.run.to_instant(s(task, "started").unwrap_or(""))?;
            let store = store_of(self.run);
            let ev = Ev::new(self.set, &store, at);
            let concept = concept_address(self.set, self.m, s(reaction, "concept").unwrap_or("")).ok_or_else(|| X::Problem("no such concept".into()))?;
            for e in arr(task.get("subject")) {
                let e = e.as_str().unwrap_or("");
                let h = self.entity(e)?;
                if !ev.is_a(Some(&h), &concept, &Value::Instant(at))? {
                    found.push(format!("task {name}: {e} is not a {}", s(reaction, "concept").unwrap_or("")));
                    continue;
                }
                let env = Env { t: Value::Instant(at), module: self.m, this: Some(Value::Entity(h.clone())), names: Rc::new(HashMap::new()), rule: None };
                let cond = match ev.evaluate(formula(reaction.get("condition").unwrap_or(&J::Null))?, &env) {
                    Err(Fail::NC(..)) => None,
                    other => Some(other?),
                };
                if !matches!(cond, Some(Value::Bool(true))) {
                    found.push(format!("task {name}: the condition of {rname} is not yes for {e}"));
                }
                if reaction.has("gather") != task.has("key") {
                    found.push(format!("task {name}: a key is given where the reaction gathers, and only there"));
                } else if let Some(g) = reaction.get("gather") {
                    let key = ev.evaluate(formula(g.get("key").unwrap_or(&J::Null))?, &env)?;
                    let stated = self.entity(task.get("key").and_then(|k| s(k, "entity")).unwrap_or(""))?;
                    if !matches!(&key, Value::Entity(x) if *x == stated) {
                        found.push(format!("task {name}: the key of {e} is not the key of the task"));
                    }
                }
            }
        }
        Ok(found)
    }
}

/// An example of the kind `agent`.
fn agent<'a>(set: &'a Set<'a>, m: usize, name: &str, c: &'a J) -> RX<(Vec<J>, Vec<String>, bool)> {
    let mut run = Run::new(set, m, c)?;
    run.load_facts(name, c)?;
    let read_rules = read_rules(set, Some(m), false)?;
    let mut fences = HashMap::new();
    for it in cards(set, m) {
        if form(&it.card) == "agent_workflow" {
            let mut list = Vec::new();
            for (k, e) in pairs(it.card.get("may_see")) {
                list.push(opening(set, m, &format!("{}.{k}", it.name), e, true)?);
            }
            fences.insert(it.name.clone(), list);
        }
    }
    let mut f = Fences { set, m, c, run: &mut run, read_rules, fences, done: vec![] };
    let mut outcomes = Vec::new();
    let mut ok = true;
    for a in arr(c.get("attempts")) {
        let r = if a.has("question") { f.read(a) } else { f.call(a) };
        match r {
            Ok((o, good)) => {
                outcomes.push(o);
                ok &= good;
            }
            Err(X::Problem(p)) => {
                if std::env::var("CORE_DEBUG").is_ok() {
                    eprintln!("{name}: {p}");
                }
                outcomes.push(obj(vec![("problem", J::Bool(true))]));
                ok = false;
            }
            Err(e) => return Err(e),
        }
    }
    let handed = f.handed_over()?;
    ok &= handed.is_empty();
    Ok((outcomes, handed, ok))
}

// --- Reactions (reactions.Asked) ------------------------------------------------------

/// An amount of time written on a card, in microseconds, if its unit is exact.
fn amount(written: &J) -> Option<Q> {
    let unit = pairs(written.get("unit"));
    if unit.len() != 1 || unit[0].1.as_str() != Some("1") {
        return None;
    }
    let seconds: i64 = match unit[0].0.as_str() {
        "second" => 1,
        "minute" => 60,
        "hour" => 3600,
        "day" => 86400,
        "week" => 604800,
        _ => return None,
    };
    let n = decimal_exact(s(written, "number").unwrap_or(""))?;
    Some(n * q(seconds) * q(1_000_000))
}

fn react<'a>(set: &'a Set<'a>, m: usize, name: &str, c: &'a J) -> RX<Vec<String>> {
    let zone_text = s(c, "zone").unwrap_or("+00:00");
    let reactions: Vec<(String, &'a J)> = cards(set, m).iter().filter(|i| form(&i.card) == "reaction").map(|i| (i.name.clone(), &i.card)).collect();
    let reaction = |r: &str| reactions.iter().find(|(n, _)| n == r).map(|(_, c)| *c);
    let steps = arr(c.get("steps"));
    let mut found: Vec<String> = Vec::new();
    let head = |kind: &str| -> Vec<(&str, J)> {
        vec![
            ("form", J::s("example")),
            ("kind", J::s(kind)),
            ("title", c.get("title").cloned().unwrap_or(J::s(name))),
            ("explanation", c.get("explanation").cloned().unwrap_or(J::s(name))),
            ("zone", J::s(zone_text)),
        ]
    };
    // The starting facts end where the clock starts: the baseline.
    let mut first = Run::new(set, m, c)?;
    first.load_facts(name, c)?;
    let start = first.facts.iter().map(|f| f.recorded.us).max().unwrap_or(i128::MIN);
    let mut before: Vec<J> = Vec::new();
    let mut step_cards: Vec<Option<&'static J>> = Vec::new();
    for step in steps {
        match step.get("action") {
            None => step_cards.push(None),
            Some(action) => {
                let mut a = vec![
                    ("recorded", action.get("recorded").cloned().unwrap_or(J::Null)),
                    ("facts", action.get("facts").cloned().unwrap_or(J::Arr(vec![]))),
                    ("result", obj(vec![("accepted", J::Bool(true))])),
                ];
                for w in ["actor", "approver"] {
                    if let Some(v) = action.get(w) {
                        a.push((w, v.clone()));
                    }
                }
                let mut card = head("accept");
                card.push(("facts", obj(vec![("as_in", J::s(name)), ("rows", J::Arr(before.clone()))])));
                card.push(("action", obj(a)));
                step_cards.push(Some(leak(obj(card))));
                for f in arr(action.get("facts")) {
                    before.push(f.clone().with("recorded", action.get("recorded").cloned().unwrap_or(J::Null)));
                }
            }
        }
    }
    let mut all = head("compute");
    all.push(("facts", obj(vec![("as_in", J::s(name)), ("rows", J::Arr(before))])));
    let all: &'static J = leak(obj(all));
    let mut run = Run::new(set, m, all)?;
    run.load_facts(&format!("{name}_with_its_steps"), all)?;
    let store = store_of(&run);
    let mut watched: Vec<(String, Vec<Rc<str>>)> = Vec::new();
    for f in &store.facts {
        if f.prop == TYPE_PROPERTY {
            if let Value::Concept(a) = &f.value {
                match watched.iter_mut().find(|(c, _)| **c == **a) {
                    Some((_, list)) => {
                        if !list.contains(&f.entity) {
                            list.push(f.entity.clone())
                        }
                    }
                    None => watched.push((a.to_string(), vec![f.entity.clone()])),
                }
            }
        }
    }
    let state = |r: &str, e: &Rc<str>, t: i128, known: i128| -> RX<bool> {
        let card = reaction(r).unwrap();
        let ev = Ev::new(set, &store, Instant { us: known, off: run.zone });
        let env = Env { t: Value::Instant(Instant { us: t, off: run.zone }), module: m, this: Some(Value::Entity(e.clone())), names: Rc::new(HashMap::new()), rule: None };
        match ev.evaluate(formula(card.get("condition").unwrap_or(&J::Null))?, &env) {
            Ok(Value::Bool(b)) => Ok(b),
            Ok(_) | Err(Fail::NC(..)) => Ok(false),
            Err(e) => Err(X::Fail(e)),
        }
    };
    let given = |node: &J, e: &Rc<str>, t: i128, known: i128| -> RX<Value> {
        let ev = Ev::new(set, &store, Instant { us: known, off: run.zone });
        let env = Env { t: Value::Instant(Instant { us: t, off: run.zone }), module: m, this: Some(Value::Entity(e.clone())), names: Rc::new(HashMap::new()), rule: None };
        Ok(ev.evaluate(formula(node)?, &env)?)
    };
    let same = |value: &J, result: &Value| -> RX<bool> {
        if let Some(e) = s(value, "entity") {
            return Ok(matches!(result, Value::Entity(x) if Some(x) == run.entities.get(e)));
        }
        let expected = run.expected(leak(obj(vec![("op", J::s("value")), ("value", value.clone())])))?;
        Ok(crate::examples::same(&expected, result))
    };
    let entities_of = |r: &str| -> Vec<Rc<str>> {
        let concept = concept_address(set, m, reaction(r).and_then(|c| s(c, "concept")).unwrap_or(""));
        concept.and_then(|a| watched.iter().find(|(c, _)| *c == a).map(|(_, l)| l.clone())).unwrap_or_default()
    };
    let instant = |text: &str| -> RX<i128> { Ok(run.to_instant(text)?.us) };
    let second: i128 = 1_000_000;
    let mut times: Vec<i128> = Vec::new();
    for (k, step) in steps.iter().enumerate() {
        let k = k + 1;
        let text = s(step, "clock").or_else(|| step.get("action").and_then(|a| s(a, "recorded"))).unwrap_or("");
        times.push(instant(text)?);
        let previous = if k > 1 { times[k - 2] } else { start };
        if times[k - 1] < previous {
            found.push(format!("step {k}: its time is before the step before it"));
        }
        if let Some(cardk) = step_cards[k - 1] {
            let line = run_action(set, m, &format!("{name}_step_{k}"), cardk);
            let passed = line.get("status").and_then(|x| x.as_str()) == Some("ran") && line.get("action_as_expected").map(|x| x.is_true()).unwrap_or(false);
            if !passed {
                found.push(format!("step {k}: the action is not accepted"));
            }
        }
    }
    // Every firing stated.
    let mut listed: Vec<(usize, String, String, i128, bool)> = Vec::new();
    for (k, step) in steps.iter().enumerate() {
        let k = k + 1;
        let now = times[k - 1];
        let before = if k > 1 { times[k - 2] } else { start };
        for firing in arr(step.get("fires")) {
            let r = s(firing, "reaction").unwrap_or("");
            let wh = format!("step {k}, {r}");
            let card = match reaction(r) {
                Some(cd) => cd,
                None => {
                    found.push(format!("{wh}: no such reaction"));
                    continue;
                }
            };
            let members: Vec<&J> = match firing.get("members").and_then(|x| x.as_arr()).filter(|a| !a.is_empty()) {
                Some(a) => a.iter().collect(),
                None => vec![firing],
            };
            if firing.has("members") != card.has("gather") {
                found.push(format!("{wh}: the reaction {}", if card.has("gather") { "gathers" } else { "does not gather" }));
                continue;
            }
            let mut ats: Vec<i128> = Vec::new();
            for mb in members {
                let en = s(mb, "entity").unwrap_or("");
                let e = match run.entities.get(en) {
                    Some(e) => e.clone(),
                    None => {
                        found.push(format!("{wh}: no such entity: {en}"));
                        continue;
                    }
                };
                if !mb.has("at") && step.has("clock") {
                    found.push(format!("{wh}: a firing in a step of the clock states its time"));
                    continue;
                }
                let at = match s(mb, "at") {
                    Some(t) => instant(t)?,
                    None => now,
                };
                let late = mb.has("late");
                ats.push(at);
                listed.push((k, r.to_string(), en.to_string(), at, late));
                if at > now {
                    found.push(format!("{wh}, {en}: its time is after the step"));
                }
                if late {
                    if s(card, "late") != Some("fire_marked") {
                        found.push(format!("{wh}, {en}: marked late, and the reaction does not say fire_marked"));
                    }
                    if !state(r, &e, at, now)? {
                        found.push(format!("{wh}, {en}: the condition is not yes at its time, as known now"));
                    }
                    if state(r, &e, at - second, now)? {
                        found.push(format!("{wh}, {en}: the condition is yes already before its time"));
                    }
                    if state(r, &e, at, at)? && !fault(24) {
                        found.push(format!("{wh}, {en}: marked late, yet known at its time"));
                    }
                } else {
                    if !firing.has("members") && at <= before && step.has("clock") {
                        found.push(format!("{wh}, {en}: its time is not within the step"));
                    }
                    if !state(r, &e, at, at)? {
                        found.push(format!("{wh}, {en}: the condition is not yes at its time"));
                    }
                    if state(r, &e, at - second, at - second)? && !fault(27) {
                        found.push(format!("{wh}, {en}: the condition is yes already just before its time"));
                    }
                }
                if firing.has("members") {
                    let key = given(card.get("gather").and_then(|g| g.get("key")).unwrap_or(&J::Null), &e, at, now)?;
                    if !same(firing.get("key").unwrap_or(&J::Null), &key)? {
                        found.push(format!("{wh}, {en}: its key is not the key stated"));
                    }
                }
            }
            if firing.has("members") && !ats.is_empty() {
                if let Some(w) = card.get("gather").and_then(|g| g.get("window")).and_then(amount) {
                    let spread = ats.iter().max().unwrap() - ats.iter().min().unwrap();
                    if Q::from_integer(BigInt::from(spread)) > w {
                        found.push(format!("{wh}: the members do not lie within one window"));
                    }
                }
            }
            let consequence = card.get("consequence").cloned().unwrap_or(J::Null);
            if consequence.has("action_kind") && !firing.has("members") && !ats.is_empty() {
                let e = run.entities.get(s(firing, "entity").unwrap_or("")).cloned().ok_or_else(|| X::Problem("no such entity".into()))?;
                for part in ["entities", "given"] {
                    let stated = pairs(firing.get(part));
                    let formulas = pairs(consequence.get(part));
                    let a: BTreeSet<&String> = stated.iter().map(|(k, _)| k).collect();
                    let b: BTreeSet<&String> = formulas.iter().map(|(k, _)| k).collect();
                    if a != b {
                        found.push(format!("{wh}: the {part} stated are not those of the consequence"));
                        continue;
                    }
                    for (key, node) in formulas {
                        let st = get(stated, key).unwrap();
                        let value = if part == "entities" { obj(vec![("entity", st.clone())]) } else { st.clone() };
                        if !same(&value, &given(node, &e, ats[0], ats[0])?)? {
                            found.push(format!("{wh}: {part}.{key} is not what the formula gives"));
                        }
                    }
                }
            } else if firing.has("entities") || firing.has("given") {
                found.push(format!("{wh}: only a kind of action takes entities and parts"));
            }
        }
    }
    // A change from not yes to yes between the ends of a step must be listed.
    let mut changed: BTreeSet<(String, String)> = BTreeSet::new();
    for (k, step) in steps.iter().enumerate() {
        let k = k + 1;
        let now = times[k - 1];
        let before = if k > 1 { times[k - 2] } else { start };
        let by_clock = step.has("clock");
        let earlier = if by_clock { before } else { now - second };
        for (r, card) in &reactions {
            for e in entities_of(r) {
                if state(r, &e, earlier, earlier)? || !state(r, &e, now, now)? {
                    continue;
                }
                let key = (r.clone(), e.to_string());
                let first = !changed.contains(&key) && !listed.iter().any(|(j, lr, le, _, _)| *j < k && (lr, le) == (&key.0, &key.1));
                changed.insert(key.clone());
                if card.has("once_per") && !first {
                    continue;
                }
                if !by_clock && s(card, "late") == Some("skip") {
                    continue;
                }
                let fits = |lr: &String, le: &String, at: i128, late: bool| (lr, le) == (&key.0, &key.1) && (late || (earlier < at && at <= now));
                if let Some(g) = card.get("gather") {
                    let w = match g.get("window").and_then(amount) {
                        Some(w) => w,
                        None => continue,
                    };
                    if !w.is_integer() {
                        continue;
                    }
                    let w: i128 = num_traits::ToPrimitive::to_i128(&w.to_integer()).unwrap_or(i128::MAX / 8);
                    if *times.last().unwrap() < now + w || !state(r, &e, now + w, now + w)? {
                        continue;
                    }
                    if !listed.iter().any(|(j, lr, le, at, late)| *j >= k && fits(lr, le, *at, *late)) {
                        found.push(format!("step {k}: {r} changes to yes for {e}, and no firing gathers it"));
                    }
                } else if !listed.iter().any(|(j, lr, le, at, late)| *j == k && fits(lr, le, *at, *late)) {
                    found.push(format!("step {k}: {r} changes to yes for {e}, and no firing is stated"));
                }
            }
        }
    }
    let _ = parse_offset(zone_text);
    Ok(found)
}

// --- The examples of one module ------------------------------------------------------

/// Whether the read rules of a module cannot be installed: then no example
/// of the set installed with it can be judged (`read_rules.Installed`).
pub fn rules_refused(set: &Set, m: usize) -> bool {
    cards(set, m).iter().filter(|i| form(&i.card) == "read_rule").any(|it| {
        let own = OWN.contains(&set.pool.modules[m].address.as_str());
        opening(set, m, &it.name, &it.card, own).is_err()
    })
}

fn problem_line() -> J {
    obj(vec![("problem", J::Bool(true)), ("as_expected", J::Bool(false))])
}

/// Every example of the system's forms in a module, in the neutral form.
/// `refused`: the read rules of the set it is installed with cannot be.
pub fn run_forms<'a>(set: &'a Set<'a>, m: usize, refused: bool) -> Vec<(String, J)> {
    let mut lines = Vec::new();
    let with_rules = has_read_rules(set);
    let workflow_doc = cards(set, m).iter().any(|i| form(&i.card) == "agent_workflow");
    for it in cards(set, m) {
        let c = &it.card;
        if form(c) != "example" {
            continue;
        }
        let name = it.name.as_str();
        let debug = |e: &X| {
            if std::env::var("CORE_DEBUG").is_ok() {
                eprintln!("{name}: {e:?}");
            }
        };
        let line = match s(c, "kind") {
            Some("sees" | "message_out" | "answer") if refused && with_rules => problem_line(),
            Some(k @ ("message_in" | "message_out" | "answer")) => {
                let mut out: Vec<(&str, J)> = Vec::new();
                let mut ok = true;
                if k != "message_out" {
                    let (n, good, standard) = message_in(set, m, name, c);
                    out.push(("in", n));
                    if let Some(st) = standard {
                        out.push(("standard", J::Bool(st)));
                    }
                    ok &= good;
                }
                if k != "message_in" {
                    if with_rules {
                        match message_read(set, m, name, c) {
                            Ok((sentj, closed, good)) => {
                                out.push(("sent", sentj));
                                out.push(("closed", closed));
                                ok &= good;
                            }
                            Err(e) => {
                                debug(&e);
                                lines.push((name.to_string(), problem_line()));
                                continue;
                            }
                        }
                    } else {
                        let got = (|| -> RX<J> {
                            let mut run = Run::new(set, m, c)?;
                            run.load_facts(name, c)?;
                            sent(&mut run, c)
                        })();
                        if let Err(e) = &got {
                            debug(e);
                        }
                        out.push(("sent", sent_neutral(&got)));
                        ok &= message_out_ok(c, &got);
                    }
                }
                out.push(("as_expected", J::Bool(ok)));
                obj(out)
            }
            Some("sees") => match sees(set, m, name, c, workflow_doc) {
                Ok((qs, ok)) => obj(vec![("questions", J::Arr(qs)), ("as_expected", J::Bool(ok))]),
                Err(e) => {
                    debug(&e);
                    problem_line()
                }
            },
            Some("agent") => match agent(set, m, name, c) {
                Ok((attempts, handed, ok)) => obj(vec![
                    ("attempts", J::Arr(attempts)),
                    ("handed_over", J::Arr(handed.iter().map(|h| J::s(h)).collect())),
                    ("as_expected", J::Bool(ok)),
                ]),
                Err(e) => {
                    debug(&e);
                    problem_line()
                }
            },
            Some("react") => match react(set, m, name, c) {
                Ok(found) => obj(vec![("found", J::Arr(found.iter().map(|h| J::s(h)).collect())), ("as_expected", J::Bool(found.is_empty()))]),
                Err(e) => {
                    debug(&e);
                    problem_line()
                }
            },
            _ => continue,
        };
        lines.push((name.to_string(), line));
    }
    lines
}

#[allow(dead_code)]
fn unused(_: &At, _: &BigInt) -> bool {
    BigInt::zero().is_negative() || BigInt::zero().is_odd()
}

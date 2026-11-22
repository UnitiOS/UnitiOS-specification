//! The evaluator: computes the rules of the compiled model at (T, R), as
//! form/06 defines it; ported from the reference calculator's `Evaluator`
//! (compute.py), with the system's extensions of the rule language
//! (format.md), ported from the stand-in `extensions.py`.
//!
//! It reads formulas as the small compiler leaves them: at the level of
//! meaning, names as written, looked up in the module set by the linker.

use crate::link::{At, Pool, Want};
use crate::json::J;
use crate::model::{Kind, ValueType};
use crate::ops::{self, *};
use crate::store::*;
use crate::value::*;
use num_bigint::BigInt;
use num_traits::{Signed, Zero};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;


fn nota<T>(e: String) -> R<T> {
    Err(Fail::Notation(e))
}

/// What a module set holds beyond the linker's lookup: the ordered choice
/// lists and the kinds of action, both the system's.
pub struct Set<'a> {
    pub pool: &'a Pool,
    pub installed: Vec<usize>,
    pub ordered: Ordered,
    pub kinds: BTreeSet<String>,
}

impl<'a> Set<'a> {
    pub fn new(pool: &'a Pool, top: usize) -> R<Set<'a>> {
        let installed = pool.installed(top).map_err(Fail::Notation)?;
        let mut ordered = Vec::new();
        let mut kinds = BTreeSet::new();
        for &m in &installed {
            for it in &pool.modules[m].content {
                if it.kind == Kind::ChoiceList && it.card.get("ordered").map(|o| o.is_true()).unwrap_or(false) {
                    ordered.push((format!("{}/{}", pool.modules[m].address, it.name), it.own_choices.clone()));
                }
                if it.kind == Kind::System("action_kind".into()) {
                    kinds.insert(it.name.clone());
                }
            }
        }
        Ok(Set { pool, installed, ordered, kinds })
    }

    pub fn find(&self, m: usize, name: &str, want: Want) -> R<At> {
        self.pool.find(m, name, want).map_err(Fail::Notation)
    }

    pub fn find_optional(&self, m: usize, name: &str) -> R<Option<At>> {
        self.pool.find_optional(m, name).map_err(Fail::Notation)
    }

    /// CONCEPT-12: the concept at `type_address` is `concept` or a child of it.
    pub fn is_a(&self, type_address: &str, concept: &str) -> R<bool> {
        Ok(self.pool.ancestors(type_address, &self.installed).map_err(Fail::Notation)?.iter().any(|a| a == concept))
    }
}

// --- Local names, deferred values -------------------------------------------------

#[derive(Clone)]
pub enum Slot<'a> {
    V(Value),
    D(Rc<Deferred<'a>>),
}

pub struct Deferred<'a> {
    expr: &'a J,
    env: Env<'a>,
    stack: Vec<Frame<'a>>,
    state: RefCell<Option<R<Value>>>,
}

#[derive(Clone)]
pub struct Env<'a> {
    pub t: Value,
    pub module: usize,
    pub this: Option<Value>,
    pub names: Rc<HashMap<String, Slot<'a>>>,
    pub rule: Option<At>,
}

#[derive(Clone)]
struct Frame<'a> {
    rule: At,
    entity: Option<Rc<str>>,
    args: Vec<Slot<'a>>,
}

/// The parts of the action being checked, for a constraint (06 §2.12) and
/// the system's parts of it (format.md, "Reading the action").
#[derive(Clone)]
pub struct ActionParts {
    pub actor: Value,
    pub approver: Value,
    pub kind: Value,
    pub task: Value,
    pub on_behalf_of: Value,
}

pub struct Ev<'a> {
    pub set: &'a Set<'a>,
    pub store: &'a Store,
    pub r: Instant,
    pub zone: i64,
    pub action: Option<ActionParts>,
    pub before: Option<&'a Ev<'a>>,
    stack: RefCell<Vec<Frame<'a>>>,
    /// The write gate's use of kept values (stage 4.5), and what each value
    /// being computed reads.
    pub kept: Option<crate::kept::Use>,
    reads: RefCell<Vec<HashSet<crate::kept::Dep>>>,
    /// Set while a kept timeline is set against the facts.
    no_kept: std::cell::Cell<bool>,
}

fn op_of(n: &J) -> &str {
    n.get("op").and_then(|o| o.as_str()).unwrap_or("")
}

fn str_of<'j>(n: &'j J, k: &str) -> &'j str {
    n.get(k).and_then(|o| o.as_str()).unwrap_or("")
}

fn is_binder(n: &J) -> bool {
    n.has("bind")
}

fn positional(n: &J) -> &[J] {
    n.get("args").and_then(|a| a.as_arr()).map(|a| a.as_slice()).unwrap_or(&[])
}

fn named<'j>(n: &'j J, k: &str) -> Option<&'j J> {
    n.get("named").and_then(|x| x.get(k))
}

pub fn unit_from_json(x: &J) -> R<Unit> {
    let mut m = BTreeMap::new();
    for (c, p) in x.as_obj().ok_or_else(|| Fail::Notation("a unit is a map".into()))? {
        unit_group(c)?;
        let p: i64 = p.as_str().unwrap_or("").parse().map_err(|_| Fail::Notation("a power is whole".into()))?;
        *m.entry(c.clone()).or_insert(0) += p;
    }
    Ok(Unit::from_map(m))
}

fn fraction(s: &str) -> R<Q> {
    let bad = || Fail::Notation(format!("not a fraction: {s}"));
    let (a, b) = s.split_once('/').ok_or_else(bad)?;
    let a: BigInt = a.parse().map_err(|_| bad())?;
    let b: BigInt = b.parse().map_err(|_| bad())?;
    Ok(Q::new(a, b))
}

/// A fixed value at the level of meaning.
pub fn fixed(v: &J) -> R<Value> {
    if let Some(n) = v.get("number") {
        let text = n.as_str().unwrap_or("");
        // A formula of the compiled model holds a fraction; a card as written
        // (the result of an example) the number as the document writes it.
        let x = if text.contains('/') { fraction(text)? } else { crate::model::decimal(text).map_err(Fail::Notation)? };
        let u = match v.get("unit") {
            Some(u) => unit_from_json(u)?,
            None => Unit::default(),
        };
        return Ok(Value::Num(x, u));
    }
    if let Some(p) = v.get("percent") {
        return Ok(Value::num(crate::model::decimal(p.as_str().unwrap_or("")).map_err(Fail::Notation)? / q(100)));
    }
    if let Some(t) = v.get("text") {
        return Ok(Value::text(t.as_str().unwrap_or(""), v.get("lang").and_then(|l| l.as_str())));
    }
    if let Some(b) = v.get("yes_no") {
        return Ok(Value::Bool(b.is_true()));
    }
    if let Some(d) = v.get("date") {
        return Ok(Value::Date(parse_date(d.as_str().unwrap_or(""))?));
    }
    if let Some(i) = v.get("instant") {
        return Ok(Value::Instant(parse_instant(i.as_str().unwrap_or(""))?));
    }
    nota(format!("a fixed value of an unknown kind: {}", crate::json::canonical(v)))
}

fn unit_arg(n: &J) -> R<Unit> {
    if let Some(u) = n.get("unit") {
        return unit_from_json(u);
    }
    if op_of(n) == "name" {
        return parse_unit(str_of(n, "name"));
    }
    nota("a unit is expected".into())
}

fn report_topmost<T>(failed: Vec<Fail>) -> R<()> {
    let _ = std::marker::PhantomData::<T>;
    let mut best: Option<Fail> = None;
    for e in failed {
        let better = match (&best, &e) {
            (None, _) => true,
            (Some(Fail::NC(a, _)), Fail::NC(b, _)) => !fault(12) && reason_rank(b) < reason_rank(a),
            _ => false,
        };
        if better {
            best = Some(e);
        }
    }
    match best {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn is_nc(e: &Fail) -> bool {
    matches!(e, Fail::NC(..))
}

type Tie = (i128, i128, Rc<str>);

impl<'a> Ev<'a> {
    pub fn new(set: &'a Set<'a>, store: &'a Store, r: Instant) -> Ev<'a> {
        Ev {
            set,
            store,
            r,
            zone: store.zone,
            action: None,
            before: None,
            stack: RefCell::new(Vec::new()),
            kept: None,
            reads: RefCell::new(Vec::new()),
            no_kept: std::cell::Cell::new(false),
        }
    }

    /// A calculation, with what it reads (step 5: the write gate that runs
    /// on finds what a constraint read, to know what a later action touches).
    pub fn with_reads<T>(&self, f: impl FnOnce() -> T) -> (T, HashSet<crate::kept::Dep>) {
        self.reads.borrow_mut().push(HashSet::new());
        let x = f();
        let reads = self.reads.borrow_mut().pop().unwrap();
        (x, reads)
    }

    /// A calculation with what it reads, kept from the calculations around
    /// it: a member's share reads the member's facts, and what holds the
    /// share reads the kept timeline instead (agg.rs).
    pub fn with_own_reads<T>(&self, f: impl FnOnce() -> T) -> (T, HashSet<crate::kept::Dep>) {
        let outer = std::mem::take(&mut *self.reads.borrow_mut());
        let r = self.with_reads(f);
        *self.reads.borrow_mut() = outer;
        r
    }

    /// What a value being computed reads.
    fn read(&self, d: crate::kept::Dep) {
        for r in self.reads.borrow_mut().iter_mut() {
            r.insert(d.clone());
        }
    }

    fn is_constraint(&self, rule: At) -> bool {
        self.pool().item(rule).kind == Kind::Rule("constraint".into())
    }

    /// A rule whose value is kept for the write gate: a computed property,
    /// or a constraint that does not read the action.
    fn keepable(&self, rule: At) -> bool {
        let item = self.pool().item(rule);
        match item.kind.name().as_str() {
            "computed" => item.parameters.is_empty() && item.concept.is_some(),
            _ if self.is_constraint(rule) => !crate::gate::reads_action(item.formula.as_ref().unwrap()),
            _ => false,
        }
    }

    fn pool(&self) -> &'a Pool {
        self.set.pool
    }

    // --- Entities and type ----------------------------------------------------------

    pub fn type_facts(&self, entity: &Rc<str>, t: &Value) -> Vec<usize> {
        self.read(crate::kept::Dep::Pair(entity.clone(), TYPE_PROPERTY.to_string()));
        self.store.valid_facts(entity, TYPE_PROPERTY, t, self.r, false)
    }

    fn concept_of(&self, f: usize) -> Rc<str> {
        match &self.store.fact(f).value {
            Value::Concept(c) => c.clone(),
            _ => Rc::from(""),
        }
    }

    pub fn is_a(&self, entity: Option<&Rc<str>>, concept: &str, t: &Value) -> R<bool> {
        let entity = match entity {
            Some(e) => e,
            None => return Ok(false),
        };
        for f in self.type_facts(entity, t) {
            if self.set.is_a(&self.concept_of(f), concept)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn fact_tie(&self, f: usize) -> Tie {
        let x = self.store.fact(f);
        (self.store.instant(&x.valid).us, if fault(9) { 0 } else { x.recorded.us }, x.entity.clone())
    }

    /// The tie-breaker (06 §2.6): the valid time of the earliest type fact at
    /// T, its recorded time, then the identifier (PROOF-31).
    pub fn tie_key(&self, entity: &Rc<str>, t: &Value) -> R<Tie> {
        let facts = self.type_facts(entity, t);
        match facts.first() {
            None => nc("undefined order", format!("{entity} has no type fact valid at T")),
            Some(&f) => Ok(self.fact_tie(f)),
        }
    }

    /// `all(C, c.p = this)` through who refers to whom (step 5): the
    /// entities with a fact of `p` whose value is `this`, then the same
    /// filter as over every entity of C. Every entity the filter keeps has
    /// such a fact, so the result is the same; set against every entity of C
    /// for a store in memory, and in the judge's rung 3 for one on storage.
    fn all_referring(&self, n: &'a J, b: &'a J, concept: &str, env: &Env<'a>) -> R<Option<Value>> {
        let (prop_name, address, target) = match self.referring_pattern(b, env) {
            Some(x) => x,
            None => return Ok(None),
        };
        self.all_referring_to(n, b, concept, env, prop_name, address, target)
    }

    /// `c.p = this` (or `this = c.p`), `p` a recorded property, `this` an
    /// entity: the property's name and address, and the entity.
    fn referring_pattern(&self, b: &'a J, env: &Env<'a>) -> Option<(&'a str, String, Rc<str>)> {
        let binder = match b.get("bind").and_then(|x| x.as_arr()) {
            Some(v) if v.len() == 1 => v[0].as_str().unwrap_or(""),
            _ => return None,
        };
        let body = match b.get("body") {
            Some(x) if op_of(x) == "equal" => x,
            _ => return None,
        };
        let is_this = |x: Option<&J>| x.map(|x| op_of(x) == "this").unwrap_or(false);
        let get_of_binder = |x: Option<&'a J>| -> Option<&'a str> {
            let x = x?;
            if op_of(x) != "get" {
                return None;
            }
            let from = x.get("from")?;
            if op_of(from) == "name" && str_of(from, "name") == binder {
                x.get("name").and_then(|v| v.as_str())
            } else {
                None
            }
        };
        let (a, c) = (body.get("a"), body.get("b"));
        let prop_name = match (get_of_binder(a), get_of_binder(c)) {
            (Some(p), _) if is_this(c) => p,
            (_, Some(p)) if is_this(a) => p,
            _ => return None,
        };
        if env.names.contains_key(binder) {
            return None; // the binder hides a name: read as written
        }
        let prop = match self.set.find(env.module, prop_name, Want::PropertyOrRule) {
            Ok(at) if self.pool().item(at).kind == Kind::Property => at,
            _ => return None,
        };
        let target = match &env.this {
            Some(Value::Entity(x)) => x.clone(),
            _ => return None,
        };
        Some((prop_name, self.pool().address(prop), target))
    }

    #[allow(clippy::too_many_arguments)]
    fn all_referring_to(&self, n: &'a J, b: &'a J, concept: &str, env: &Env<'a>, prop_name: &str, address: String, target: Rc<str>) -> R<Option<Value>> {
        self.read(crate::kept::Dep::Refs(address.clone(), target.clone()));
        let mut found: Vec<(Tie, Rc<str>)> = Vec::new();
        for h in self.store.refs(&address, &target) {
            let facts = self.type_facts(&h, &env.t);
            let mut any = false;
            for &f in &facts {
                if self.set.is_a(&self.concept_of(f), concept)? {
                    any = true;
                    break;
                }
            }
            if any {
                found.push((self.fact_tie(facts[0]), h));
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        let mut kept = Vec::new();
        for (_, h) in found {
            if as_yes_no(self.bind(b, env, &[Value::Entity(h.clone())])?, "all")? {
                kept.push(h);
            }
        }
        let fast = Value::Coll(Rc::new(kept.into_iter().map(Value::Entity).collect()), false);
        if self.store.live.is_none() || std::env::var("CORE_CHECK_ALL").is_ok() {
            // set against every entity of C
            let mut slow = Vec::new();
            for h in self.entities_of(concept, &env.t)? {
                if as_yes_no(self.bind(b, env, &[Value::Entity(h.clone())])?, "all")? {
                    slow.push(Value::Entity(h));
                }
            }
            crate::kernel::count(|c| c.referring += 1);
            if format!("{:?}", Value::Coll(Rc::new(slow), false)) != format!("{fast:?}") {
                crate::kernel::note(format!("who refers to whom answers other than every entity: all({concept}, {prop_name} = {target})"));
            }
        }
        let _ = n;
        Ok(Some(fast))
    }

    /// `count(all(C, c.p = this))` or `sum(all(C, c.p = this), c → …)` from
    /// a kept timeline (agg.rs), for a store that runs on, at the latest
    /// knowledge; `None` where it is not kept.
    fn kept_aggregate(&self, n: &'a J, env: &Env<'a>, is_count: bool) -> R<Option<Value>> {
        let live = match &self.store.live {
            Some(l) => l.clone(),
            None => return Ok(None),
        };
        if self.r.us < self.store.latest || self.no_kept.get() || std::env::var("CORE_NO_KEPT").is_ok() {
            return Ok(None);
        }
        let all_node = match positional(n).first() {
            Some(x) if op_of(x) == "call" && str_of(x, "name") == "all" => x,
            _ => return Ok(None),
        };
        let filter = match Self::second_binder(all_node) {
            Some(b) => b,
            None => return Ok(None),
        };
        let body = if is_count {
            if positional(n).len() != 1 {
                return Ok(None);
            }
            None
        } else {
            match Self::second_binder(n) {
                Some(b) if plain_body(b) => Some(b),
                _ => return Ok(None),
            }
        };
        let (_, prop, x) = match self.referring_pattern(filter, env) {
            Some(p) => p,
            None => return Ok(None),
        };
        let concept = self.pool().address(self.set.find(env.module, str_of(&positional(all_node)[0], "name"), Want::Concept)?);
        let site = n as *const J as usize;
        let aggs = &live.aggs;
        aggs.sites.borrow_mut().entry(site).or_insert((prop.clone(), concept.clone()));
        let key = (site, x.clone());
        let accepted = live.accepted();
        // the timeline at the accepted facts, built when first asked or touched unasked
        let build = aggs.map.borrow().get(&key).map(|t| t.stale).unwrap_or(true);
        if build {
            let since = std::time::Instant::now();
            let view = Store::view(&live, accepted, live.latest.get());
            let ev = Ev::new(self.set, &view, self.r);
            let mut tl = crate::agg::Timeline::new();
            for c in view.refs(&prop, &x) {
                match ev.share_of(&c, &x, &concept, filter, body, env)?.and_then(|s| as_shares(s, &mut tl.unit, &mut tl.numbers)) {
                    Some(steps) => tl.change(&vec![], &steps),
                    None => {
                        tl.plain = false;
                        break;
                    }
                }
            }
            {
                let mut map = aggs.map.borrow_mut();
                let limit = aggs.limit.get();
                if limit > 0 && map.len() >= limit && !map.contains_key(&key) {
                    map.clear();
                }
                if fault(65) && limit > 0 && map.len() + 1 >= limit {
                    tl.change(&vec![], &vec![(i128::MIN, crate::value::Value::Bool(true), Some((crate::value::Q::from_integer(1.into()), true)))]);
                }
                map.insert(key.clone(), tl);
            }
            crate::agg::spend(crate::agg::BUILD, since);
        }
        if !aggs.map.borrow().get(&key).map(|t| t.plain).unwrap_or(false) {
            return Ok(None);
        }
        // the view after an action not yet accepted: the members it touches,
        // their shares before and after it
        let mut overlay: crate::agg::Overlay = Vec::new();
        if self.store.limit > accepted {
            let okey = (site, x.clone(), self.store.limit);
            let known = aggs.overlay.borrow().get(&okey).cloned();
            overlay = match known {
                Some(o) => o,
                None => {
                    let since = std::time::Instant::now();
                    // a member: an entity with a fact of the property naming x,
                    // read from its own facts, not from the list of all members
                    let is_member = |c: &Rc<str>| {
                        live.positions(c, &prop, self.store.limit)
                            .into_iter()
                            .any(|p| matches!(&live.fact(p).value, Value::Entity(y) if y == &x))
                    };
                    let mut touched: Vec<Rc<str>> = Vec::new();
                    let mut asked: Vec<Rc<str>> = Vec::new();
                    for i in accepted..self.store.limit {
                        let f = self.store.fact(i);
                        if asked.contains(&f.entity) {
                            continue;
                        }
                        asked.push(f.entity.clone());
                        if is_member(&f.entity) {
                            touched.push(f.entity.clone());
                        }
                    }
                    let view = Store::view(&live, accepted, live.latest.get());
                    let ev_before = Ev::new(self.set, &view, self.r);
                    let mut o: crate::agg::Overlay = Vec::new();
                    for c in touched {
                        let old = ev_before.share_of(&c, &x, &concept, filter, body, env)?;
                        let new = self.share_of(&c, &x, &concept, filter, body, env)?;
                        let mut map = aggs.map.borrow_mut();
                        let tl = map.get_mut(&key).unwrap();
                        let old = old.and_then(|s| as_shares(s, &mut tl.unit, &mut tl.numbers));
                        let new = new.and_then(|s| as_shares(s, &mut tl.unit, &mut tl.numbers));
                        match (old, new) {
                            (Some(a), Some(b)) => o.push((c, a, b)),
                            _ => return Ok(None),
                        }
                    }
                    aggs.overlay.borrow_mut().insert(okey, o.clone());
                    crate::agg::spend(crate::agg::DIFFERENCE, since);
                    o
                }
            };
        }
        let t = ops::instant_of(&env.t, self.zone).us;
        let mut map = aggs.map.borrow_mut();
        let tl = map.get_mut(&key).unwrap();
        let (mut sum, mut with_unit, mut members) = tl.at(t);
        for (_, old, new) in &overlay {
            let old = crate::agg::Timeline::share_at(old, t);
            let new = crate::agg::Timeline::share_at(new, t);
            if let Some((q, u)) = old {
                sum -= q;
                with_unit -= u as i64;
                members -= 1;
            }
            if let Some((q, u)) = new {
                sum += q;
                with_unit += u as i64;
                members += 1;
            }
        }
        if fault(51) && members > 0 {
            members -= 1;
        }
        let unit = tl.unit.clone();
        drop(map);
        self.read(crate::kept::Dep::Refs(prop.clone(), x.clone()));
        self.read(crate::kept::Dep::Agg(site, x.clone()));
        let value = if is_count {
            Value::num(Q::from_integer(members.into()))
        } else {
            match unit {
                Some(u) if with_unit > 0 => Value::Num(sum, u),
                _ => Value::Num(sum, Unit::default()),
            }
        };
        crate::kernel::count(|c| c.kept += 1);
        if std::env::var("CORE_CHECK_KEPT").is_ok() {
            self.no_kept.set(true);
            let fresh = self.call(n, env);
            self.no_kept.set(false);
            if format!("{:?}", fresh) != format!("{:?}", Ok::<Value, Fail>(value.clone())) {
                crate::kernel::note(format!("a kept timeline differs from the facts: {} of {x} at {t}: kept {value:?}, computed {fresh:?}", str_of(n, "name")));
            }
        }
        Ok(Some(value))
    }

    /// A member's share over valid time, from its own facts (agg.rs): at
    /// the start of time and at every valid time of the facts the share
    /// reads; `None` if the share reads more than the member's own facts,
    /// or is not a number.
    #[allow(clippy::type_complexity)]
    fn share_of(&self, c: &Rc<str>, x: &Rc<str>, concept: &str, filter: &'a J, body: Option<&'a J>, env: &Env<'a>) -> R<Option<Vec<(i128, Value, Option<(Q, Unit)>)>>> {
        let live = self.store.live.clone().unwrap();
        let begin = i128::MIN / 4;
        let mut times: BTreeMap<i128, Value> = BTreeMap::new();
        times.insert(begin, Value::Instant(Instant { us: begin, off: 0 }));
        let mut done: BTreeSet<i128> = BTreeSet::new();
        let mut pairs: HashSet<String> = HashSet::new();
        let mut steps: Vec<(i128, Value, Option<(Q, Unit)>)> = Vec::new();
        loop {
            let next = times.iter().find(|(k, _)| !done.contains(*k)).map(|(k, v)| (*k, v.clone()));
            let (k, t) = match next {
                Some(x) => x,
                None => break,
            };
            done.insert(k);
            let e = Env { t: t.clone(), module: env.module, this: Some(Value::Entity(x.clone())), names: Rc::new(HashMap::new()), rule: env.rule };
            let (share, reads) = self.with_own_reads(|| -> R<Option<Value>> {
                if !self.is_a(Some(c), concept, &t)? {
                    return Ok(None);
                }
                if !as_yes_no(self.bind(filter, &e, &[Value::Entity(c.clone())])?, "all")? {
                    return Ok(None);
                }
                match body {
                    None => Ok(Some(Value::num(q(1)))),
                    Some(b) => Ok(Some(self.bind(b, &e, &[Value::Entity(c.clone())])?)),
                }
            });
            for d in reads {
                match d {
                    crate::kept::Dep::Pair(ent, p) if ent == *c => {
                        if pairs.insert(p.clone()) {
                            for (v, pos) in live.valid_times(c, &p, self.r.us, self.store.limit) {
                                times.entry(v).or_insert_with(|| self.store.fact(pos).valid.clone());
                            }
                        }
                    }
                    _ => return Ok(None),
                }
            }
            let share = match share {
                Ok(None) => None,
                Ok(Some(Value::Num(n, u))) => Some((n, u)),
                Ok(Some(_)) => return Ok(None),
                Err(e) if is_nc(&e) => return Ok(None),
                Err(e) => return Err(e),
            };
            steps.push((k, t, share));
        }
        steps.sort_by_key(|s| s.0);
        let mut out: Vec<(i128, Value, Option<(Q, Unit)>)> = Vec::new();
        for s in steps {
            if out.last().map(|l| l.2 == s.2).unwrap_or(false) {
                continue;
            }
            out.push(s);
        }
        Ok(Some(out))
    }

    pub fn entities_of(&self, concept: &str, t: &Value) -> R<Vec<Rc<str>>> {
        let mut result: Vec<(Tie, Rc<str>)> = Vec::new();
        self.read(crate::kept::Dep::Types);
        for h in self.store.entities() {
            let facts = self.type_facts(&h, t);
            let mut any = false;
            for &f in &facts {
                if self.set.is_a(&self.concept_of(f), concept)? {
                    any = true;
                    break;
                }
            }
            if any {
                result.push((self.fact_tie(facts[0]), h));
            }
        }
        result.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(result.into_iter().map(|(_, h)| h).collect())
    }

    // --- Reading properties -----------------------------------------------------------

    fn force(&self, s: &Slot<'a>) -> R<Value> {
        match s {
            Slot::V(v) => Ok(v.clone()),
            Slot::D(d) => {
                if d.state.borrow().is_none() {
                    let saved = std::mem::replace(&mut *self.stack.borrow_mut(), d.stack.clone());
                    let r = self.evaluate(d.expr, &d.env);
                    *self.stack.borrow_mut() = saved;
                    *d.state.borrow_mut() = Some(r);
                }
                d.state.borrow().as_ref().unwrap().clone()
            }
        }
    }

    fn forced(&self, args: &[Slot<'a>]) -> R<Vec<Value>> {
        args.iter().map(|a| self.force(a)).collect()
    }

    fn defer(&self, expr: &'a J, env: &Env<'a>) -> Slot<'a> {
        Slot::D(Rc::new(Deferred { expr, env: env.clone(), stack: self.stack.borrow().clone(), state: RefCell::new(None) }))
    }

    /// `x.s` for an entity: a recorded property, a computed property, or a
    /// helper (appendix A §2.5).
    pub fn read_property(&self, entity: &Rc<str>, name: &str, args: Option<Vec<Slot<'a>>>, t: &Value, module: usize, query: bool) -> R<Value> {
        let at = self.set.find(module, name, Want::PropertyOrRule)?;
        let item = self.pool().item(at);
        if item.kind == Kind::Property {
            if args.is_some() {
                return nota(format!("property {name} has no parameters"));
            }
            return self.property_value(entity, at, t);
        }
        let kind = item.kind.name();
        if !(kind == "computed" || kind == "helper") || item.concept.is_none() {
            return nota(format!("{name} is not a property, a computed property, or a helper of a concept"));
        }
        if query && kind == "helper" {
            return nota(format!("helper {name} MUST NOT be read as a property (CALC-7)"));
        }
        let mut args = args.unwrap_or_default();
        if kind != "helper" {
            args = self.forced(&args)?.into_iter().map(Slot::V).collect();
        }
        self.compute(at, Some(entity.clone()), args, t)
    }

    pub fn property_value(&self, entity: &Rc<str>, prop: At, t: &Value) -> R<Value> {
        let many = self.pool().item(prop).value_type.as_ref().map(|v| v.many).unwrap_or(false);
        self.read(crate::kept::Dep::Pair(entity.clone(), self.pool().address(prop)));
        let facts = self.store.valid_facts(entity, &self.pool().address(prop), t, self.r, !many);
        let values = facts.iter().map(|&f| self.store.value_of(f, self.r)).collect::<R<Vec<_>>>()?;
        if many {
            return Ok(Value::Coll(Rc::new(values), false));
        }
        if values.len() > 1 {
            return nota(format!("{entity}.{} has {} values at T (FACT-14)", self.pool().item(prop).name, values.len()));
        }
        Ok(values.into_iter().next().unwrap_or(Value::Empty))
    }

    // --- Computing rules ------------------------------------------------------------------

    /// The result of a rule for an entity, at T (06 §2.3). For the write
    /// gate, a kept value where one may be used, set against the facts.
    pub fn compute(&self, rule: At, entity: Option<Rc<str>>, args: Vec<Slot<'a>>, t: &Value) -> R<Value> {
        if let (Some(u), Some(e)) = (&self.kept, &entity) {
            if args.is_empty() && self.keepable(rule) && self.stack.borrow().iter().all(|f| self.is_constraint(f.rule)) {
                let key = crate::kept::key(&self.pool().address(rule), e, t);
                let latest = self.r.us >= self.store.latest;
                crate::kernel::count(|c| if latest { c.asked += 1 } else { c.asked_past += 1 });
                let kept = if latest { crate::kept::lookup(u, &key) } else { None };
                self.reads.borrow_mut().push(HashSet::new());
                let fresh = self.compute_from_facts(rule, entity.clone(), args, t);
                let reads = self.reads.borrow_mut().pop().unwrap();
                if latest {
                    crate::kept::keep(u, key.clone(), &fresh, reads);
                }
                return crate::kept::used(&key, kept, fresh);
            }
        }
        self.compute_from_facts(rule, entity, args, t)
    }

    fn compute_from_facts(&self, rule: At, entity: Option<Rc<str>>, args: Vec<Slot<'a>>, t: &Value) -> R<Value> {
        let item = self.pool().item(rule);
        if args.len() != item.parameters.len() {
            return nota(format!("{} requires {} parameters, given {}", item.name, item.parameters.len(), args.len()));
        }
        if let Some(c) = &item.concept {
            let concept = self.set.find(rule.m, c, Want::Concept)?;
            if !self.is_a(entity.as_ref(), &self.pool().address(concept), t)? {
                return Ok(Value::Empty); // CALC-54
            }
        }
        let frames = self.stack.borrow().clone();
        if entity.is_none() && frames.iter().any(|f| f.rule == rule) {
            return nota(format!("helper without a concept {} uses itself (CALC-12)", item.name));
        }
        if !fault(1) {
            for f in &frames {
                if f.rule == rule && f.entity == entity {
                    let a = self.forced(&f.args)?;
                    let b = self.forced(&args)?;
                    if a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| py_eq(x, y)) {
                        return nc("cycle", item.name.clone());
                    }
                }
            }
        }
        self.stack.borrow_mut().push(Frame { rule, entity: entity.clone(), args: args.clone() });
        let names: HashMap<String, Slot<'a>> = item.parameters.iter().cloned().zip(args).collect();
        let env = Env { t: t.clone(), module: rule.m, this: entity.map(Value::Entity), names: Rc::new(names), rule: Some(rule) };
        let formula = item.formula.as_ref().expect("a rule has its formula");
        let result = self.evaluate(formula, &env).and_then(|x| self.check_result(rule, x));
        self.stack.borrow_mut().pop();
        result
    }

    fn check_result(&self, rule: At, x: Value) -> R<Value> {
        let item = self.pool().item(rule);
        match item.kind.name().as_str() {
            "constraint" => Ok(Value::Bool(as_yes_no(x, "constraint")?)),
            "contribution" => Ok(x),
            k => self.check_type(item.result.as_ref().unwrap(), x, &item.name, k == "computed"),
        }
    }

    /// The result matches its card (CALC-8, CALC-24); for a computed
    /// property also CALC-21 and its direction (06 §2.10).
    pub fn check_type(&self, vt: &ValueType, x: Value, what: &str, last: bool) -> R<Value> {
        if x.is_empty() {
            return Ok(x);
        }
        if vt.many {
            return match x {
                Value::Coll(m, _) => Ok(Value::Coll(
                    Rc::new(m.iter().map(|v| self.check_single(vt, v.clone(), what, last)).collect::<R<Vec<_>>>()?),
                    false,
                )),
                other => nota(format!("{what}: the result is {}, although it has many values", other.type_name())),
            };
        }
        self.check_single(vt, x, what, last)
    }

    fn check_single(&self, vt: &ValueType, x: Value, what: &str, last: bool) -> R<Value> {
        let j = vt.type_name.as_str();
        let matches = match (j, &x) {
            ("date", Value::Date(_)) | ("instant", Value::Instant(_)) | ("text", Value::Text(..)) => true,
            ("number", Value::Num(..)) | ("yes_no", Value::Bool(_)) | ("choice", Value::Choice(_)) => true,
            ("reference", Value::Entity(_)) | ("collection", Value::Coll(..)) | ("record", Value::Record(_)) => true,
            ("range", Value::Range(_)) => true,
            _ => false,
        };
        if !matches {
            return nota(format!("{what}: the result is {}, although its card says {j} (CALC-8)", x.type_name()));
        }
        let (v, u) = match (&x, &vt.direction) {
            (Value::Num(v, u), Some(_)) if j == "number" => (v.clone(), u.clone()),
            _ => return Ok(x),
        };
        if vt.quantity.is_empty() {
            if !u.dimensionless() {
                return nota(format!("{what}: the result has a unit, although it has no quantity"));
            }
        } else if u.dimensionless() {
            if v.is_zero() {
                return nc("unit mismatch", format!("{what}: zero without a unit, although its card has a quantity"));
            }
            return nota(format!("{what}: the result has no unit, although it has a quantity (CALC-24)"));
        } else {
            let want: BTreeMap<String, i64> = vt.quantity.iter().cloned().collect();
            if quantity_of(&u)? != Some(want) {
                return nota(format!("{what}: the unit does not match its quantity (CALC-24)"));
            }
        }
        if last && !terminates(&v) && !fault(2) {
            return nc("needs rounding", format!("{what}: does not terminate (CALC-21)"));
        }
        if last && vt.direction.as_deref() == Some("no_direction") && v.is_negative() {
            return nc("direction violated", format!("{what}: negative, although it has no direction"));
        }
        Ok(x)
    }

    // --- Expressions ------------------------------------------------------------------------

    pub fn evaluate(&self, n: &'a J, env: &Env<'a>) -> R<Value> {
        match op_of(n) {
            "value" => fixed(n.get("value").unwrap_or(&J::Null)),
            "name" => self.name(str_of(n, "name"), env),
            "this" => env.this.clone().ok_or_else(|| Fail::Notation("this exists only in a rule of a concept".into())),
            "T" => Ok(env.t.clone()),
            "this_action" => {
                self.constraint_only(env, "this_action")?;
                let a = self.action.as_ref().unwrap();
                Ok(Value::Record(Rc::new(vec![
                    ("actor".into(), a.actor.clone()),
                    ("approver".into(), a.approver.clone()),
                    ("kind".into(), a.kind.clone()),
                    ("task".into(), a.task.clone()),
                    ("on_behalf_of".into(), a.on_behalf_of.clone()),
                ])))
            }
            "contributions" => self.contributions(env),
            "get" => self.dot(n, env),
            "call" => self.call(n, env),
            "helper" => {
                let rule = self.set.find(env.module, str_of(n, "name"), Want::Rule)?;
                let item = self.pool().item(rule);
                if item.kind != Kind::Rule("helper".into()) || item.concept.is_some() {
                    return nota(format!("{}(…) is not a helper without a concept", item.name));
                }
                let args = positional(n).iter().map(|a| self.defer(a, env)).collect();
                self.compute(rule, None, args, &env.t)
            }
            "negate" => negate(self.evaluate(n.get("x").unwrap(), env)?),
            "not" => Ok(Value::Bool(!as_yes_no(self.evaluate(n.get("x").unwrap(), env)?, "not")?)),
            "and" | "or" => {
                let or = op_of(n) == "or";
                let left = as_yes_no(self.evaluate(n.get("a").unwrap(), env)?, op_of(n))?;
                if left == or {
                    return Ok(Value::Bool(left));
                }
                Ok(Value::Bool(as_yes_no(self.evaluate(n.get("b").unwrap(), env)?, op_of(n))?))
            }
            op @ ("add" | "subtract" | "multiply" | "divide" | "in" | "equal" | "not_equal" | "less" | "at_most" | "greater"
            | "at_least") => {
                let a = self.evaluate(n.get("a").unwrap(), env)?;
                let b = self.evaluate(n.get("b").unwrap(), env)?;
                match op {
                    "add" => add(a, b),
                    "subtract" => subtract(a, b),
                    "multiply" => multiply(a, b),
                    "divide" => divide(a, b),
                    "in" => Ok(Value::Bool(within(a, b, self.zone)?)),
                    _ => Ok(Value::Bool(compare(op, a, b, self.zone, &self.set.ordered)?)),
                }
            }
            "if" => {
                let pick = as_yes_no(self.evaluate(n.get("condition").unwrap(), env)?, "if")?;
                self.evaluate(n.get(if pick { "then" } else { "else" }).unwrap(), env)
            }
            "with" => {
                let r = self.evaluate(n.get("record").unwrap(), env)?;
                let v = self.evaluate(n.get("value").unwrap(), env)?;
                with_part(r, str_of(n, "name"), v)
            }
            "let" => {
                let mut names = (*env.names).clone();
                let mut x = n;
                while op_of(x) == "let" {
                    let inner = Env { names: Rc::new(names.clone()), ..env.clone() };
                    names.insert(str_of(x, "name").to_string(), self.defer(x.get("value").unwrap(), &inner));
                    x = x.get("body").unwrap();
                }
                self.evaluate(x, &Env { names: Rc::new(names), ..env.clone() })
            }
            "record" => {
                let mut parts = Vec::new();
                for p in n.get("parts").and_then(|p| p.as_arr()).map(|a| a.as_slice()).unwrap_or(&[]) {
                    parts.push((str_of(p, "name").to_string(), self.evaluate(p.get("value").unwrap(), env)?));
                }
                Ok(Value::Record(Rc::new(parts)))
            }
            "list" => {
                let mut members = Vec::new();
                for m in n.get("members").and_then(|p| p.as_arr()).map(|a| a.as_slice()).unwrap_or(&[]) {
                    members.push(self.evaluate(m, env)?);
                }
                Ok(Value::Coll(Rc::new(members), true))
            }
            // The values of the system's forms (format.md): the reader and the
            // time of the question in a read rule, the subject and its key in
            // what a workflow may see; given by the read gate, as names.
            v @ ("reader" | "question_time" | "subject" | "subject_key") => match env.names.get(v) {
                Some(s) => self.force(&s.clone()),
                None => nota(format!("unknown name: {v}")),
            },
            other => nota(format!("cannot be computed here: {other}")),
        }
    }

    /// A local name, then a choice, then a unit (appendix A §2.5); then a
    /// kind of action, the system's (format.md).
    fn name(&self, name: &str, env: &Env<'a>) -> R<Value> {
        match self.plain_name(name, env) {
            Err(Fail::Notation(e)) => {
                if self.set.kinds.contains(name) {
                    Ok(Value::Choice(Rc::from(format!("kind of action: {name}"))))
                } else {
                    Err(Fail::Notation(e))
                }
            }
            other => other,
        }
    }

    fn plain_name(&self, name: &str, env: &Env<'a>) -> R<Value> {
        let choice = match self.set.find_optional(env.module, name)? {
            Some(at) if self.pool().item(at).kind == Kind::Choice => Some(Value::Choice(Rc::from(self.pool().address(at)))),
            _ => None,
        };
        if let Some(s) = env.names.get(name) {
            if choice.is_some() {
                return nota(format!("local name {name} equals a choice name (NOTATION-11)"));
            }
            return self.force(&s.clone());
        }
        if let Some(c) = choice {
            return Ok(c);
        }
        match parse_unit(name) {
            Ok(u) => unit_as_choice(&u),
            Err(_) => nota(format!("unknown name: {name}")),
        }
    }

    fn constraint_only(&self, env: &Env<'a>, keyword: &str) -> R<()> {
        let is_constraint = env.rule.map(|r| self.pool().item(r).kind == Kind::Rule("constraint".into())).unwrap_or(false);
        if !is_constraint {
            return nota(format!("{keyword} MAY be used only in a constraint (CALC-40)"));
        }
        if self.action.is_none() {
            return nota(format!("{keyword} can only be read while an action is checked"));
        }
        Ok(())
    }

    fn dot(&self, n: &'a J, env: &Env<'a>) -> R<Value> {
        let x = self.evaluate(n.get("from").unwrap(), env)?;
        if x.is_empty() {
            return Ok(Value::Empty);
        }
        let args = n.get("args").and_then(|a| a.as_arr());
        if let Value::Entity(e) = &x {
            let slots = args.map(|a| a.iter().map(|x| self.defer(x, env)).collect());
            return self.read_property(e, str_of(n, "name"), slots, &env.t, env.module, false);
        }
        if args.is_some() {
            return nota("only computed properties and helpers take parameters".into());
        }
        get_part(x, str_of(n, "name"))
    }

    fn bind(&self, p: &'a J, env: &Env<'a>, values: &[Value]) -> R<Value> {
        let mut names = (*env.names).clone();
        for (k, v) in p.get("bind").and_then(|b| b.as_arr()).unwrap().iter().zip(values) {
            names.insert(k.as_str().unwrap().to_string(), Slot::V(v.clone()));
        }
        self.evaluate(p.get("body").unwrap(), &Env { names: Rc::new(names), ..env.clone() })
    }

    /// The members of a collection, after its binder is computed (decision
    /// 0054, CALC-52, 06 §2.9).
    fn members(&self, n: &'a J, env: &Env<'a>, binder: Option<&'a J>, use_value: bool) -> R<(Rc<Vec<Value>>, bool, Vec<Value>)> {
        let name = str_of(n, "name");
        let (k, ordered) = as_collection(self.evaluate(&positional(n)[0], env)?, name)?;
        let unordered = !ordered && !k.iter().all(|m| matches!(m, Value::Entity(_)));
        let value = match binder {
            None => k.as_ref().clone(),
            Some(b) if ordered => k.iter().map(|m| self.bind(b, env, &[m.clone()])).collect::<R<Vec<_>>>()?,
            Some(b) if !unordered => {
                let (mut value, mut failed) = (Vec::new(), Vec::new());
                for m in k.iter() {
                    match self.bind(b, env, &[m.clone()]) {
                        Ok(v) => value.push(v),
                        Err(e) if is_nc(&e) => failed.push((m.clone(), e)),
                        Err(e) => return Err(e),
                    }
                }
                if failed.len() == 1 {
                    return Err(failed.pop().unwrap().1);
                }
                if !failed.is_empty() {
                    let mut best: Option<(Tie, Fail)> = None;
                    for (m, e) in failed {
                        let key = match &m {
                            Value::Entity(h) => self.tie_key(h, &env.t)?,
                            _ => unreachable!(),
                        };
                        if best.as_ref().map(|(b, _)| key < *b).unwrap_or(true) {
                            best = Some((key, e));
                        }
                    }
                    return Err(best.unwrap().1);
                }
                value
            }
            Some(b) => {
                let (mut value, mut failed) = (Vec::new(), Vec::new());
                for m in k.iter() {
                    match self.bind(b, env, &[m.clone()]) {
                        Ok(v) => value.push(v),
                        Err(e) if is_nc(&e) => failed.push(e),
                        Err(e) => return Err(e),
                    }
                }
                report_topmost::<()>(failed)?;
                value
            }
        };
        if use_value && unordered && value.iter().any(|x| x.is_empty()) {
            return nc("empty value", format!("empty value used for {name}"));
        }
        Ok((k, ordered, value))
    }

    fn second_binder(n: &'a J) -> Option<&'a J> {
        positional(n).get(1).filter(|b| is_binder(b))
    }

    /// The result of all contributions for `this`, from the installed modules
    /// (06 §2.11). Unordered.
    fn contributions(&self, env: &Env<'a>) -> R<Value> {
        let rule = match env.rule {
            Some(r) if self.pool().item(r).kind == Kind::Rule("computed".into()) && self.pool().item(r).open == Some(true) => r,
            _ => return nota("contributions only in the rule of an open computed property (CALC-49)".into()),
        };
        let this = match &env.this {
            Some(Value::Entity(e)) => Some(e.clone()),
            _ => None,
        };
        let (mut result, mut failed) = (Vec::new(), Vec::new());
        let mut first = true;
        for &m in &self.set.installed {
            for (i, it) in self.pool().modules[m].content.iter().enumerate() {
                if it.kind != Kind::Rule("contribution".into()) {
                    continue;
                }
                let s = At { m, i };
                let (_, destination) = self.pool().destination(s).map_err(Fail::Notation)?;
                if destination != rule {
                    continue;
                }
                if first && fault(3) {
                    first = false;
                    continue;
                }
                first = false;
                let x = self
                    .compute(s, this.clone(), vec![], &env.t)
                    .and_then(|x| self.check_type(self.pool().item(rule).result.as_ref().unwrap(), x, &it.name, false));
                match x {
                    Ok(v) => result.push(v),
                    Err(e) if is_nc(&e) => failed.push(e),
                    Err(e) => return Err(e),
                }
            }
        }
        report_topmost::<()>(failed)?;
        Ok(Value::Coll(Rc::new(result), false))
    }

    // --- Operations (06 §2.5), and the system's extensions --------------------------------------

    fn arg(&self, n: &'a J, i: usize, env: &Env<'a>) -> R<Value> {
        self.evaluate(&positional(n)[i], env)
    }

    fn named_value(&self, n: &'a J, k: &str, env: &Env<'a>) -> R<Value> {
        self.evaluate(named(n, k).ok_or_else(|| Fail::Notation(format!("{k} is required")))?, env)
    }

    fn call(&self, n: &'a J, env: &Env<'a>) -> R<Value> {
        let name = str_of(n, "name");
        let z = self.zone;
        let p = positional(n);
        match name {
            "all" => {
                let concept = self.set.find(env.module, str_of(&p[0], "name"), Want::Concept)?;
                if let Some(b) = Self::second_binder(n) {
                    if let Some(x) = self.all_referring(n, b, &self.pool().address(concept), env)? {
                        return Ok(x);
                    }
                }
                let mut entity = self.entities_of(&self.pool().address(concept), &env.t)?;
                if let Some(b) = Self::second_binder(n) {
                    let mut kept = Vec::new();
                    for h in entity {
                        if as_yes_no(self.bind(b, env, &[Value::Entity(h.clone())])?, "all")? {
                            kept.push(h);
                        }
                    }
                    entity = kept;
                }
                Ok(Value::Coll(Rc::new(entity.into_iter().map(Value::Entity).collect()), false))
            }
            "single" => single(self.arg(n, 0, env)?),
            "count" => match self.kept_aggregate(n, env, true)? {
                Some(v) => Ok(v),
                None => count(self.arg(n, 0, env)?),
            },
            "exists" => Ok(Value::Bool(!self.arg(n, 0, env)?.is_empty())),
            "unit_of" => unit_of(self.arg(n, 0, env)?),
            "before_action" => {
                self.constraint_only(env, "before_action")?;
                match self.before {
                    Some(b) => b.evaluate(&p[0], env),
                    None => nota("before_action(…) MUST NOT be inside before_action(…)".into()),
                }
            }
            "each" => {
                let (_, ordered, value) = self.members(n, env, Some(&p[1]), false)?;
                Ok(Value::Coll(Rc::new(value), ordered))
            }
            "each_merged" => {
                let (_, ordered, value) = self.members(n, env, Some(&p[1]), false)?;
                merge(value, ordered)
            }
            "group" => {
                let (k, ordered, key) = self.members(n, env, named(n, "by"), false)?;
                group_by(k.iter().cloned().zip(key).collect(), ordered, z)
            }
            "sum" => match self.kept_aggregate(n, env, false)? {
                Some(v) => Ok(v),
                None => sum_values(self.members(n, env, Self::second_binder(n), true)?.2),
            },
            "min" | "max" => {
                let values = if p.len() == 2 && !is_binder(&p[1]) {
                    vec![self.arg(n, 0, env)?, self.arg(n, 1, env)?]
                } else {
                    self.members(n, env, Self::second_binder(n), true)?.2
                };
                pick(values, name, if name == "min" { -1 } else { 1 }, z, &self.set.ordered)
            }
            "all_match" | "any_match" => {
                let values = self.members(n, env, Some(&p[1]), true)?.2;
                let mut bools = Vec::new();
                for v in values {
                    bools.push(as_yes_no(v, name)?);
                }
                Ok(Value::Bool(if name == "all_match" { bools.iter().all(|b| *b) } else { bools.iter().any(|b| *b) }))
            }
            "power" => power(self.arg(n, 0, env)?, self.arg(n, 1, env)?),
            "floor_multiple" => floor_multiple(self.arg(n, 0, env)?, self.named_value(n, "of", env)?),
            "range" => make_range(self.arg(n, 0, env)?, self.arg(n, 1, env)?, z),
            "overlap" => overlap(self.arg(n, 0, env)?, self.arg(n, 1, env)?, z),
            "append" => append_item(self.arg(n, 0, env)?, self.arg(n, 1, env)?),
            "at" => {
                let mut t = require(self.arg(n, 0, env)?, "at")?;
                if let Value::Range(r) = &t {
                    t = r.0.clone();
                }
                if !t.is_time() {
                    return nota(format!("at requires a time or a range, not {}", t.type_name()));
                }
                self.evaluate(&p[1], &Env { t, ..env.clone() })
            }
            "difference" => difference(self.arg(n, 0, env)?, self.arg(n, 1, env)?, &unit_arg(&p[2])?, z),
            "span" => span(self.arg(n, 0, env)?, &unit_arg(&p[1])?, z),
            "split" => split(self.arg(n, 0, env)?, self.named_value(n, "step", env)?, z),
            "history" => self.history(n, env),
            "convert" => convert(self.arg(n, 0, env)?, &unit_arg(named(n, "to").unwrap())?),
            "not_computable" => match self.arg(n, 0, env)? {
                Value::Text(t, _) => nc("declared by rule", t.to_string()),
                _ => nota("not_computable requires a text detail".into()),
            },
            "fold" => self.fold(n, env),
            "iterate" => {
                let limit = self.whole(self.named_value(n, "limit", env)?, "iterate, limit")?;
                let mut state = self.named_value(n, "initial", env)?;
                let mut steps = 0;
                loop {
                    if as_yes_no(self.bind(named(n, "until").unwrap(), env, &[state.clone()])?, "iterate, until")? {
                        return Ok(state);
                    }
                    if steps >= limit + fault(4) as i64 {
                        return nc(LIMIT, format!("the condition does not hold after {limit} steps"));
                    }
                    state = self.bind(named(n, "step").unwrap(), env, &[state])?;
                    steps += 1;
                }
            }
            "length" => {
                let (t, _) = self.text(self.arg(n, 0, env)?, "length")?;
                Ok(Value::num(q(t.chars().count() as i64)))
            }
            "cut" => {
                let (t, lang) = self.text(self.arg(n, 0, env)?, "cut")?;
                let start = self.whole(self.named_value(n, "from", env)?, "cut, from")?;
                let cnt = self.whole(self.named_value(n, "count", env)?, "cut, count")?;
                let chars: Vec<char> = t.chars().collect();
                if start < 1 || cnt < 0 || start - 1 + cnt > chars.len() as i64 {
                    return nc(OUTSIDE, format!("cut from {start}, {cnt} characters"));
                }
                let s: String = chars[(start - 1) as usize..(start - 1 + cnt) as usize].iter().collect();
                Ok(Value::Text(Rc::from(s), lang))
            }
            "join" => {
                let (k, ordered) = as_collection(self.arg(n, 0, env)?, "join")?;
                let (between, _) = self.text(self.named_value(n, "with", env)?, "join, with")?;
                let mut members = Vec::new();
                for m in k.iter() {
                    members.push(self.text(m.clone(), "join")?);
                }
                if !ordered && members.iter().any(|m| *m != members[0]) {
                    return nc("undefined order", "join over a collection with no order");
                }
                let langs: BTreeSet<Option<Rc<str>>> = members.iter().map(|m| m.1.clone()).collect();
                let lang = if langs.len() == 1 { langs.into_iter().next().unwrap() } else { None };
                let parts: Vec<&str> = members.iter().map(|m| &*m.0).collect();
                Ok(Value::Text(Rc::from(parts.join(&*between)), lang))
            }
            "contains" => {
                let (t, _) = self.text(self.arg(n, 0, env)?, "contains")?;
                let (part, _) = self.text(self.arg(n, 1, env)?, "contains")?;
                Ok(Value::Bool(t.contains(&*part)))
            }
            "text" => match require(self.arg(n, 0, env)?, "text")? {
                Value::Num(v, u) => {
                    if !u.dimensionless() {
                        return nc("unit mismatch", "text takes a number without a unit");
                    }
                    if !terminates(&v) {
                        return nc("needs rounding", "text of a number that does not terminate");
                    }
                    Ok(Value::text(&number_text(&v), None))
                }
                Value::Date(d) => Ok(Value::text(&d.iso(), None)),
                other => nota(format!("text is for a number or a date, not {}", other.type_name())),
            },
            "root" => self.root(n, env),
            "exp" | "ln" | "sin" | "cos" | "atan" => self.function(n, env, name),
            "pi" => {
                let pr = self.precision(n, env, &Unit::default())?;
                Ok(Value::num(floored(&|d| Ok(pi_bounds(d)), &pr)?))
            }
            "filter" => {
                let (k, ordered, kept) = self.members(n, env, Some(&p[1]), false)?;
                let mut out = Vec::new();
                for (m, yes) in k.iter().zip(kept) {
                    if as_yes_no(yes, "filter")? {
                        out.push(m.clone());
                    }
                }
                Ok(Value::Coll(Rc::new(out), ordered))
            }
            other => nota(format!("unknown operation: {other}")),
        }
    }

    fn history(&self, n: &'a J, env: &Env<'a>) -> R<Value> {
        let xs = &positional(n)[0];
        let x = self.evaluate(xs.get("from").unwrap(), env)?;
        let r = as_range(self.named_value(n, "in", env)?, "history")?;
        if xs.has("args") {
            return nota("history only for a recorded property (06 §2.7)".into());
        }
        let e = match x {
            Value::Empty => return Ok(Value::Empty),
            Value::Entity(e) => e,
            other => return nota(format!("history requires a property of an entity, not {}", other.type_name())),
        };
        let prop = self.set.find(env.module, str_of(xs, "name"), Want::PropertyOrRule)?;
        let item = self.pool().item(prop);
        if item.kind != Kind::Property {
            return nota("history only for a recorded property (06 §2.7)".into());
        }
        let many = item.value_type.as_ref().map(|v| v.many).unwrap_or(false);
        self.read(crate::kept::Dep::Pair(e.clone(), self.pool().address(prop)));
        self.store.history(&e, &self.pool().address(prop), &r, self.r, many)
    }

    /// The order for `fold`: by key, then by tie-breaker (06 §2.6, CALC-18).
    fn sort_by_key(&self, pairs: Vec<(Value, Value)>, ordered: bool, t: &Value) -> R<Vec<Value>> {
        let tie = |h: &Value| -> R<Option<Tie>> {
            match h {
                Value::Entity(e) => Ok(Some(self.tie_key(e, t)?)),
                _ => Ok(None),
            }
        };
        let cmp = |p: &(usize, (Value, Value)), q: &(usize, (Value, Value))| -> R<Ordering> {
            let c = match (&p.1 .1, &q.1 .1) {
                (Value::Entity(_), Value::Entity(_)) => tie(&p.1 .1)?.cmp(&tie(&q.1 .1)?),
                (a, b) => order(a.clone(), b.clone(), self.zone, &self.set.ordered)?,
            };
            if c != Ordering::Equal {
                return Ok(c);
            }
            if let (Some(sp), Some(sq)) = (tie(&p.1 .0)?, tie(&q.1 .0)?) {
                return Ok(sp.cmp(&sq));
            }
            if ordered {
                return Ok(p.0.cmp(&q.0));
            }
            if identical(&p.1 .0, &q.1 .0) {
                return Ok(Ordering::Equal);
            }
            nc("undefined order", "two members tie, are not entities, in an unordered collection")
        };
        let items: Vec<(usize, (Value, Value))> = pairs.into_iter().enumerate().collect();
        Ok(merge_sort(items, &cmp)?.into_iter().map(|(_, (m, _))| m).collect())
    }

    fn fold(&self, n: &'a J, env: &Env<'a>) -> R<Value> {
        let descending = match named(n, "descending") {
            None => false,
            Some(d) => match self.evaluate(d, env)? {
                Value::Bool(true) => true,
                _ => return nota("descending is written only as yes".into()),
            },
        };
        let (k, ordered) = as_collection(self.arg(n, 0, env)?, "fold")?;
        let mut members = match named(n, "order_by") {
            Some(ob) => {
                let mut pairs = Vec::new();
                for m in k.iter() {
                    pairs.push((m.clone(), self.bind(ob, env, &[m.clone()])?));
                }
                self.sort_by_key(pairs, ordered, &env.t)?
            }
            None if !ordered => return nota("fold over an unordered collection MUST name order_by (CALC-18)".into()),
            None => k.as_ref().clone(),
        };
        if descending && !fault(5) {
            members.reverse();
        }
        let mut state = self.named_value(n, "initial", env)?;
        for m in members {
            state = self.bind(named(n, "step").unwrap(), env, &[state, m])?;
        }
        Ok(state)
    }

    // --- The extensions' small helpers ---------------------------------------------------------

    fn text(&self, x: Value, what: &str) -> R<(Rc<str>, Option<Rc<str>>)> {
        match require(x, what)? {
            Value::Text(t, l) => Ok((t, l)),
            _ => nota(format!("{what} needs a text")),
        }
    }

    fn pure(&self, x: Value, what: &str) -> R<Q> {
        let (v, u) = match require(x, what)? {
            Value::Num(v, u) => (v, u),
            _ => return nota(format!("{what} needs a number")),
        };
        if !u.dimensionless() {
            return nc("unit mismatch", format!("{what} takes a number without a unit"));
        }
        Ok(v)
    }

    fn whole(&self, x: Value, what: &str) -> R<i64> {
        let v = self.pure(x, what)?;
        if !v.is_integer() {
            return nc(OUTSIDE, format!("{what} takes a whole number"));
        }
        to_i64(&v.to_integer())
    }

    fn precision(&self, n: &'a J, env: &Env<'a>, unit: &Unit) -> R<Q> {
        let (v, u) = match require(self.named_value(n, "to", env)?, "to")? {
            Value::Num(v, u) => (v, u),
            _ => return nota("the precision needs a number".into()),
        };
        if &u != unit {
            return nc("unit mismatch", "the precision is not in the unit of the result");
        }
        if v <= q(0) {
            return nota("the precision must be more than zero".into());
        }
        Ok(v)
    }

    fn root(&self, n: &'a J, env: &Env<'a>) -> R<Value> {
        let (x, xu) = match require(self.arg(n, 0, env)?, "root")? {
            Value::Num(v, u) => (v, u),
            _ => return nota("root needs a number".into()),
        };
        let degree = self.whole(self.arg(n, 1, env)?, "root")?;
        if degree < 2 {
            return nota("root takes a whole number of 2 or more".into());
        }
        if xu.0.iter().any(|(_, p)| p % degree != 0) {
            return nc("unit mismatch", "the root of a unit whose powers do not divide");
        }
        let unit = Unit::from_map(xu.0.iter().map(|(c, p)| (c.clone(), p / degree)).collect());
        let pr = self.precision(n, env, &unit)?;
        if x.is_negative() && degree % 2 == 0 {
            return nc(OUTSIDE, "an even root of a negative number");
        }
        let mut pd = q(1);
        for _ in 0..degree {
            pd *= &pr;
        }
        let scaled = x.abs() / pd;
        let mut k = integer_root(&floor(&scaled), degree as u32);
        if x.is_negative() && qi(k.pow(degree as u32)) != scaled {
            k += 1;
        }
        let k = if x.is_negative() { -k } else { k };
        Ok(Value::Num(qi(k) * pr, unit))
    }

    fn function(&self, n: &'a J, env: &Env<'a>, name: &str) -> R<Value> {
        let x = self.pure(self.arg(n, 0, env)?, name)?;
        let pr = self.precision(n, env, &Unit::default())?;
        let (exact_at, exact_value) = match name {
            "exp" => (q(0), q(1)),
            "ln" => (q(1), q(0)),
            "cos" => (q(0), q(1)),
            _ => (q(0), q(0)),
        };
        if name == "ln" && x <= q(0) {
            return nc(OUTSIDE, "ln of zero or less");
        }
        if x == exact_at {
            return Ok(Value::num(qi(floor(&(exact_value / &pr))) * &pr));
        }
        let v = match name {
            "exp" => floored(&|d| Ok(exp_bounds(&x, d)), &pr)?,
            "ln" => floored(&|d| Ok(ln_bounds(&x, d)), &pr)?,
            "sin" => floored(&|d| sin_cos_bounds(&x, d, true), &pr)?,
            "cos" => floored(&|d| sin_cos_bounds(&x, d, false), &pr)?,
            _ => floored(&|d| Ok(atan_bounds(&x, d)), &pr)?,
        };
        Ok(Value::num(v))
    }
}

/// A stable merge sort whose comparison may fail.
/// A body of `sum` that reads only its member: names only the member, no
/// `this`, no T, no binder inside (agg.rs).
fn plain_body(b: &J) -> bool {
    let binder = match b.get("bind").and_then(|x| x.as_arr()) {
        Some(v) if v.len() == 1 => v[0].as_str().unwrap_or("").to_string(),
        _ => return false,
    };
    fn walk(x: &J, binder: &str) -> bool {
        match x {
            J::Obj(pairs) => {
                if x.get("bind").is_some() {
                    return false;
                }
                match x.get("op").and_then(|o| o.as_str()) {
                    Some("this" | "T" | "this_action" | "helper") => return false,
                    Some("name") => return x.get("name").and_then(|n| n.as_str()) == Some(binder),
                    Some("get") if x.get("from").is_none() => return false,
                    Some("value") => return true,
                    _ => {}
                }
                pairs.iter().all(|(_, v)| walk(v, binder))
            }
            J::Arr(a) => a.iter().all(|v| walk(v, binder)),
            _ => true,
        }
    }
    b.get("body").map(|x| walk(x, &binder)).unwrap_or(false)
}

/// Shares as a timeline holds them: a number of the timeline's unit, or a
/// zero without a unit; `None` for any other.
fn as_shares(steps: Vec<(i128, Value, Option<(Q, Unit)>)>, unit: &mut Option<Unit>, numbers: &mut bool) -> Option<crate::agg::Steps> {
    let mut out = Vec::new();
    for (k, t, s) in steps {
        let share = match s {
            None => None,
            Some((n, u)) if u.dimensionless() && n.is_zero() => Some((n, false)),
            Some((n, u)) if u.dimensionless() => {
                // a number without a unit: a timeline of plain numbers
                match unit {
                    None => {
                        *numbers = true;
                        Some((n, false))
                    }
                    Some(_) => return None,
                }
            }
            Some((n, u)) => match unit {
                Some(v) if *v == u => Some((n, true)),
                Some(_) => return None,
                None if *numbers => return None,
                None => {
                    *unit = Some(u);
                    Some((n, true))
                }
            },
        };
        out.push((k, t, share));
    }
    Some(out)
}

fn merge_sort<T: Clone>(v: Vec<T>, cmp: &dyn Fn(&T, &T) -> R<Ordering>) -> R<Vec<T>> {
    if v.len() <= 1 {
        return Ok(v);
    }
    let mid = v.len() / 2;
    let right = merge_sort(v[mid..].to_vec(), cmp)?;
    let left = merge_sort(v[..mid].to_vec(), cmp)?;
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::with_capacity(v.len());
    while i < left.len() && j < right.len() {
        if cmp(&right[j], &left[i])? == Ordering::Less {
            out.push(right[j].clone());
            j += 1;
        } else {
            out.push(left[i].clone());
            i += 1;
        }
    }
    out.extend_from_slice(&left[i..]);
    out.extend_from_slice(&right[j..]);
    Ok(out)
}

#[allow(unused_imports)]
use ops::get_part as _get_part;

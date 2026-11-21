//! The facts that were recorded, read as form/01 §2.5 reads them; ported
//! from the reference calculator's `FactStore` (compute.py). A fact is never
//! changed (FACT-3). Built through storage: see kernel.rs (stage 4.4).

use crate::ops::{instant_of, time_cmp};
use crate::value::*;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// The base property type, owned by the form (02 §2.1).
pub const TYPE_PROPERTY: &str = "standard/type";

pub const VALUE_KINDS: [&str; 3] = ["statement", "replacement", "correction"];

pub fn is_value_kind(k: &str) -> bool {
    VALUE_KINDS.contains(&k)
}

/// An action that records facts, with its provenance (01 §2.4).
#[derive(Clone, Debug)]
pub struct Action {
    pub recorded: Instant,
    pub actor: Rc<str>,
    pub approver: Option<Rc<str>>,
}

#[derive(Clone, Debug)]
pub struct Fact {
    pub entity: Rc<str>,
    pub prop: String,
    pub value: Value,
    pub valid: Value,
    pub recorded: Instant,
    pub kind: String,
    pub target: Option<usize>,
    pub label: Option<String>,
    pub order: usize,
    pub action: usize,
}

/// A fact read from a store: borrowed from memory, or shared from the
/// cache of a store on storage.
pub enum FactRef<'s> {
    Borrowed(&'s Fact),
    Owned(Rc<Fact>),
}

impl std::ops::Deref for FactRef<'_> {
    type Target = Fact;
    fn deref(&self) -> &Fact {
        match self {
            FactRef::Borrowed(f) => f,
            FactRef::Owned(f) => f,
        }
    }
}

pub struct Store {
    /// The facts, in memory; empty for a store on storage (`live`).
    pub facts: Vec<Fact>,
    pub actions: Vec<Action>,
    pub zone: i64,
    index: HashMap<(Rc<str>, String), Vec<usize>>,
    /// Who refers to whom (step 5): per property and entity referred to, the
    /// entities with a fact of that property whose value is that entity.
    refs: HashMap<(String, Rc<str>), Vec<Rc<str>>>,
    /// A store on storage that runs on (step 5): the facts read from the
    /// kernel through a cache; this store sees the first `limit` of them.
    pub live: Option<Rc<crate::live::Live>>,
    pub limit: usize,
    /// The latest recorded time of any fact: a question at R at or after it
    /// is asked as of the latest knowledge.
    pub latest: i128,
    /// The fast paths over storage (stage 4.5); none for a store in memory.
    pub fast: Option<std::rc::Rc<crate::fast::Fast>>,
}

impl Store {
    /// The fact store, through storage (stage 4.4): written by the kernel's
    /// single writer, then read back from the journal, the value store and
    /// the per-entity index.
    pub fn new(facts: Vec<Fact>, actions: Vec<Action>, zone: i64) -> Store {
        crate::kernel::through(facts, actions, zone)
    }

    /// The fact store held in memory only.
    pub fn in_memory(facts: Vec<Fact>, actions: Vec<Action>, zone: i64) -> Store {
        let mut index: HashMap<(Rc<str>, String), Vec<usize>> = HashMap::new();
        for (i, f) in facts.iter().enumerate() {
            index.entry((f.entity.clone(), f.prop.clone())).or_default().push(i);
        }
        let mut refs: HashMap<(String, Rc<str>), Vec<Rc<str>>> = HashMap::new();
        for f in &facts {
            if let Value::Entity(x) = &f.value {
                let list = refs.entry((f.prop.clone(), x.clone())).or_default();
                if !list.contains(&f.entity) {
                    list.push(f.entity.clone());
                }
            }
        }
        let latest = facts.iter().map(|f| f.recorded.us).max().unwrap_or(i128::MIN);
        let limit = facts.len();
        Store { facts, actions, zone, index, refs, live: None, limit, latest, fast: None }
    }

    /// A store on storage that runs on: the first `limit` facts of `live`.
    pub fn view(live: &Rc<crate::live::Live>, limit: usize, latest: i128) -> Store {
        Store {
            facts: vec![],
            actions: vec![],
            zone: live.zone,
            index: HashMap::new(),
            refs: HashMap::new(),
            live: Some(live.clone()),
            limit,
            latest,
            fast: None,
        }
    }

    pub fn len(&self) -> usize {
        match &self.live {
            Some(_) => self.limit,
            None => self.facts.len(),
        }
    }

    /// One fact by its position.
    pub fn fact(&self, i: usize) -> FactRef<'_> {
        match &self.live {
            Some(l) => FactRef::Owned(l.fact(i)),
            None => FactRef::Borrowed(&self.facts[i]),
        }
    }

    /// The entities with a fact of `prop` whose value is `target`, in the
    /// order of their first such fact (step 5).
    pub fn refs(&self, prop: &str, target: &Rc<str>) -> Vec<Rc<str>> {
        match &self.live {
            Some(l) => l.refs(prop, target, self.limit),
            None => self.refs.get(&(prop.to_string(), target.clone())).cloned().unwrap_or_default(),
        }
    }

    fn of(&self, entity: &Rc<str>, prop: &str) -> &[usize] {
        self.index.get(&(entity.clone(), prop.to_string())).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Every entity that has a type fact, in the order it was written.
    /// Every entity that a fact is about, in the order the facts are written
    /// (the stand-ins' `entities_of(state)`).
    pub fn entities_all(&self) -> Vec<Rc<str>> {
        assert!(self.live.is_none(), "every entity of a store on storage is not read");
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for f in &self.facts {
            if seen.insert(f.entity.clone()) {
                out.push(f.entity.clone());
            }
        }
        out
    }

    pub fn entities(&self) -> Vec<Rc<str>> {
        if let Some(l) = &self.live {
            return l.typed(self.limit);
        }
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for f in &self.facts {
            if f.prop == TYPE_PROPERTY && seen.insert(f.entity.clone()) {
                out.push(f.entity.clone());
            }
        }
        out
    }

    pub fn instant(&self, t: &Value) -> Instant {
        instant_of(t, self.zone)
    }

    fn not_after(&self, a: &Value, b: &Value) -> bool {
        time_cmp(a, b, self.zone) != Ordering::Greater
    }

    pub fn root_target(&self, mut f: usize) -> usize {
        while self.fact(f).kind == "correction" {
            match self.fact(f).target {
                Some(t) => f = t,
                None => break,
            }
        }
        f
    }

    /// The facts valid at T, as known as of R (01 §2.5, FACT-17). One value:
    /// one timeline; many values, the type included: per value (decision 0053).
    pub fn valid_facts(&self, entity: &Rc<str>, prop: &str, t: &Value, r: Instant, single: bool) -> Vec<usize> {
        if let Some(l) = &self.live {
            return l.valid_facts(entity, prop, crate::ops::instant_of(t, self.zone).us, r.us, single, self.limit);
        }
        let slow = self.valid_facts_slow(entity, prop, t, r, single);
        match &self.fast {
            Some(fast) => fast.valid_facts(self, entity, prop, t, r, single, &slow),
            None => slow,
        }
    }

    /// The slow path: straight from the facts.
    pub fn valid_facts_slow(&self, entity: &Rc<str>, prop: &str, t: &Value, r: Instant, single: bool) -> Vec<usize> {
        let known: Vec<usize> =
            self.of(entity, prop).iter().copied().filter(|&i| fault(8) || self.facts[i].recorded.us <= r.us).collect();
        let discarded: HashSet<usize> = known
            .iter()
            .filter(|&&i| matches!(self.facts[i].kind.as_str(), "correction" | "retraction"))
            .filter(|&&i| !(fault(6) && self.facts[i].kind == "correction"))
            .filter_map(|&i| self.facts[i].target)
            .collect();
        let remaining: Vec<usize> =
            known.into_iter().filter(|i| !discarded.contains(i) && self.not_after(&self.facts[*i].valid, t)).collect();
        if single {
            let timeline: Vec<usize> =
                remaining.into_iter().filter(|&i| is_value_kind(&self.facts[i].kind) || self.facts[i].kind == "ending").collect();
            if timeline.is_empty() {
                return vec![];
            }
            let key = |i: usize| (self.instant(&self.facts[i].valid).us, self.facts[i].recorded.us);
            let latest = timeline.iter().map(|&i| key(i)).max().unwrap();
            return timeline.into_iter().filter(|&i| key(i) == latest && is_value_kind(&self.facts[i].kind)).collect();
        }
        let mut ended = HashSet::new();
        for &g in &remaining {
            let origin = self.root_target(g);
            if matches!(self.facts[origin].kind.as_str(), "replacement" | "ending") {
                if let Some(t) = self.facts[origin].target {
                    ended.insert(self.root_target(t));
                }
            }
        }
        let mut result: Vec<usize> =
            remaining.into_iter().filter(|&i| is_value_kind(&self.facts[i].kind) && !ended.contains(&self.root_target(i))).collect();
        result.sort_by_key(|&i| (self.instant(&self.facts[i].valid).us, self.facts[i].recorded.us, self.facts[i].order));
        result
    }

    pub fn is_redacted(&self, f: usize, r: Instant) -> bool {
        if let Some(l) = &self.live {
            return l.is_redacted(f, r.us, self.limit);
        }
        let x = &self.facts[f];
        self.of(&x.entity, &x.prop)
            .iter()
            .any(|&g| self.facts[g].target == Some(f) && self.facts[g].kind == "redaction" && self.facts[g].recorded.us <= r.us)
    }

    /// The value of a valid fact. A redacted value cannot be used (01 §2.5 step 4).
    pub fn value_of(&self, f: usize, r: Instant) -> R<Value> {
        if self.is_redacted(f, r) {
            return nc("redacted", "the value has been redacted");
        }
        Ok(self.fact(f).value.clone())
    }

    /// `history(x.s, in: r)` (06 §2.5, 0057 T7).
    pub fn history(&self, entity: &Rc<str>, prop: &str, range: &(Value, Value), r: Instant, many: bool) -> R<Value> {
        let known: Vec<usize> = match &self.live {
            Some(l) => l.positions(entity, prop, self.limit).into_iter().filter(|&i| self.fact(i).recorded.us <= r.us).collect(),
            None => self.of(entity, prop).iter().copied().filter(|&i| self.facts[i].recorded.us <= r.us).collect(),
        };
        let mut points: Vec<Value> = vec![range.0.clone(), range.1.clone()];
        points.extend(known.iter().map(|&i| self.fact(i).valid.clone()));
        if points.iter().any(|p| matches!(p, Value::Instant(_))) {
            points = points.iter().map(|p| Value::Instant(self.instant(p))).collect();
        }
        let start = points[0].clone();
        let end = points[1].clone();
        let mut cuts: Vec<Value> = vec![start.clone()];
        for t in &points[2..] {
            if time_cmp(&start, t, self.zone) == Ordering::Less
                && time_cmp(t, &end, self.zone) == Ordering::Less
                && !cuts.iter().any(|c| time_cmp(c, t, self.zone) == Ordering::Equal)
            {
                cuts.push(t.clone());
            }
        }
        cuts.sort_by(|a, b| time_cmp(a, b, self.zone));
        let record = |f: usize, a: &Value, b: &Value| -> R<Value> {
            Ok(Value::Record(Rc::new(vec![
                ("value".into(), self.value_of(f, r)?),
                ("range".into(), Value::Range(Rc::new((a.clone(), b.clone())))),
            ])))
        };
        if many {
            let mut open: HashMap<usize, usize> = HashMap::new(); // fact -> entry
            let mut records: Vec<(Value, Value, usize)> = Vec::new();
            for (i, t) in cuts.iter().enumerate() {
                let slice_end = cuts.get(i + 1).cloned().unwrap_or_else(|| end.clone());
                for f in self.valid_facts(entity, prop, t, r, false) {
                    match open.get(&f) {
                        Some(&e) if time_cmp(&records[e].1, t, self.zone) == Ordering::Equal => records[e].1 = slice_end.clone(),
                        _ => {
                            open.insert(f, records.len());
                            records.push((t.clone(), slice_end.clone(), f));
                        }
                    }
                }
            }
            let members = records.iter().map(|(a, b, f)| record(*f, a, b)).collect::<R<Vec<_>>>()?;
            return Ok(Value::Coll(Rc::new(members), false));
        }
        let mut slices: Vec<(Value, Value, Vec<usize>)> = Vec::new();
        for (i, t) in cuts.iter().enumerate() {
            let slice_end = cuts.get(i + 1).cloned().unwrap_or_else(|| end.clone());
            let facts = self.valid_facts(entity, prop, t, r, true);
            match slices.last_mut() {
                Some(last) if last.2 == facts => last.1 = slice_end,
                _ => slices.push((t.clone(), slice_end, facts)),
            }
        }
        let mut members = Vec::new();
        for (a, b, facts) in &slices {
            for &f in facts {
                members.push(record(f, a, b)?);
            }
        }
        Ok(Value::Coll(Rc::new(members), true))
    }
}

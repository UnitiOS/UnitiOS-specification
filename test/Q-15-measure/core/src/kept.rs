//! Kept values read by the write gate (stage 4.5; C3, what is kept ready):
//! the results of computed properties and of constraints, per entity and
//! valid time, at the latest knowledge. They follow the stream of recorded
//! facts: each value names what it read — a property of an entity, or the
//! types of every entity — and a new fact of what it read discards it, to be
//! computed again from the facts. While an action is checked, a value kept
//! for the state before it is used only when the action's facts touch
//! nothing it read. Never used for a past R.
//!
//! Criterion 2: every kept value used is set against a calculation from the
//! facts, made beside it; a difference is noted. Updating by adding a
//! difference (a sum, a count) is not built here: a value is computed again.

use crate::json::canonical;
use crate::kernel::{count, note};
use crate::store::{Store, TYPE_PROPERTY};
use crate::value::*;
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What a value read.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Dep {
    Pair(Rc<str>, String),
    /// Every entity's types: the entities of a concept.
    Types,
    /// The entities with a fact of a property whose value is an entity
    /// (step 5: `all(C, c.p = this)`).
    Refs(String, Rc<str>),
    /// A kept timeline: a place in a formula, and the entity (agg.rs).
    Agg(usize, Rc<str>),
}

/// How an evaluator of the write gate may use kept values: for the state
/// recorded before the action (None), or for the state after it, with what
/// its facts touch.
#[derive(Clone, Debug)]
pub struct Use {
    pub set: String,
    pub after: Option<HashSet<Dep>>,
}

type Key = (String, Rc<str>, String);

struct Table {
    set: String,
    zone: i64,
    followed: Vec<[u8; 32]>,
    entries: HashMap<Key, (R<Value>, HashSet<Dep>)>,
}

thread_local! {
    static TABLE: RefCell<Option<Table>> = const { RefCell::new(None) };
}

fn fingerprint(x: &impl std::fmt::Debug) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(format!("{x:?}").as_bytes());
    h.finalize().into()
}

fn hits(reads: &HashSet<Dep>, touched: &HashSet<Dep>) -> bool {
    touched.iter().any(|d| match d {
        Dep::Types => !fault(39) && reads.contains(&Dep::Types),
        pair => reads.contains(pair),
    })
}

/// The facts a fact touches: its property of its entity; every entity's
/// types, for a type; who refers to the entity its value names.
pub fn touched_by(entity: &Rc<str>, prop: &str, value: &Value) -> Vec<Dep> {
    let mut v = vec![Dep::Pair(entity.clone(), prop.to_string())];
    if prop == TYPE_PROPERTY {
        v.push(Dep::Types);
    }
    if let Value::Entity(x) = value {
        if !fault(44) {
            v.push(Dep::Refs(prop.to_string(), x.clone()));
        }
    }
    v
}

/// The kept values follow the recorded facts up to `store`: the facts
/// added since are read from the stream, and every value that read what
/// they touch is discarded. Facts that are not a continuation — another
/// example, an action undone — discard every value.
pub fn follow(set: &str, store: &Store) {
    let prints: Vec<[u8; 32]> = store.facts.iter().map(fingerprint).collect();
    TABLE.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(table) = t.as_mut() {
            if table.set == set && table.zone == store.zone && prints.starts_with(&table.followed) {
                for f in &store.facts[table.followed.len()..] {
                    if fault(37) {
                        continue;
                    }
                    let touched: HashSet<Dep> = touched_by(&f.entity, &f.prop, &f.value).into_iter().collect();
                    table.entries.retain(|_, (_, reads)| !hits(reads, &touched));
                }
                table.followed = prints;
                return;
            }
        }
        *t = Some(Table { set: set.to_string(), zone: store.zone, followed: prints, entries: HashMap::new() });
    });
}

pub fn key(rule: &str, entity: &Rc<str>, t: &Value) -> Key {
    (rule.to_string(), entity.clone(), format!("{t:?}"))
}

/// The kept value, if one may be used.
pub fn lookup(u: &Use, key: &Key) -> Option<R<Value>> {
    TABLE.with(|t| {
        let t = t.borrow();
        let table = t.as_ref()?;
        if table.set != u.set {
            return None;
        }
        let (value, reads) = table.entries.get(key)?;
        match &u.after {
            Some(touched) if hits(reads, touched) && !fault(38) => None,
            _ => Some(value.clone()),
        }
    })
}

/// Keep a value computed from the facts: a result, or "not computable".
pub fn keep(u: &Use, key: Key, value: &R<Value>, reads: HashSet<Dep>) {
    if !matches!(value, Ok(_) | Err(Fail::NC(..))) {
        return;
    }
    if let Some(touched) = &u.after {
        if hits(&reads, touched) {
            return; // a value of the state after the action, not yet recorded
        }
    }
    TABLE.with(|t| {
        if let Some(table) = t.borrow_mut().as_mut() {
            if table.set == u.set {
                table.entries.entry(key).or_insert((value.clone(), reads));
            }
        }
    });
}

fn shown(x: &R<Value>) -> String {
    match x {
        Ok(v) => format!("{v:?}"),
        Err(Fail::NC(k, _)) => format!("not computable: {k}"),
        Err(other) => format!("{other:?}"),
    }
}

/// The value used: the kept one, set against the one computed from the facts.
pub fn used(key: &Key, kept: Option<R<Value>>, fresh: R<Value>) -> R<Value> {
    match kept {
        Some(k) => {
            count(|c| c.kept += 1);
            if shown(&k) != shown(&fresh) {
                note(format!(
                    "a kept value differs from the facts: {} of {} at {}: kept {}, computed {}",
                    key.0,
                    key.1,
                    key.2,
                    canonical(&crate::json::J::s(&shown(&k))),
                    shown(&fresh)
                ));
            }
            k
        }
        None => fresh,
    }
}

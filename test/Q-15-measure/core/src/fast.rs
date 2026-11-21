//! The fast paths over storage (stage 4.5): the per-entity index in SQLite
//! and the two-range cards in DuckDB, each answering "which facts are valid
//! at T, as known at R" — the question every reading of facts comes down
//! to (01 §2.5). Criterion 2: on every question asked, both answer what the
//! slow path answers straight from the facts (store.rs); a difference is
//! noted. The latest knowledge is served from the index, the past from the
//! cards. The kept values read by the write gate are in kept.rs.
//!
//! The cards are built from the facts by their own construction, not by
//! asking the slow path: every fact with valid from / until and known from /
//! until, several rows per fact where a later fact changed it; a question
//! at two times is then a range filter. Rules are never put into SQL.

use crate::kernel::{count, note, Kernel, Row};
use crate::ops::instant_of;
use crate::store::{is_value_kind, Fact, Store};
use crate::value::*;
use duckdb::{params, Config, Connection};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

type K<T> = Result<T, String>;

fn e<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

/// The column engine, one per run, embedded: the cards of every store of a
/// case, each store under its own number.
struct Engine {
    db: Connection,
    next: i64,
}

thread_local! {
    static ENGINE: std::cell::RefCell<Option<Engine>> = const { std::cell::RefCell::new(None) };
}

const CARDS: &str = "CREATE OR REPLACE TABLE card(store BIGINT, entity VARCHAR, prop VARCHAR, many BOOLEAN, fact BIGINT,
    vkey BIGINT, rkey BIGINT, valid_from BIGINT, valid_until BIGINT, known_from BIGINT, known_until BIGINT)";

fn engine<T>(f: impl FnOnce(&mut Engine) -> K<T>) -> K<T> {
    ENGINE.with(|x| {
        let mut x = x.borrow_mut();
        if x.is_none() {
            let db = Connection::open_in_memory_with_flags(Config::default().threads(1).map_err(e)?).map_err(e)?;
            db.execute_batch(CARDS).map_err(e)?;
            *x = Some(Engine { db, next: 0 });
        }
        f(x.as_mut().unwrap())
    })
}

/// The engine closed before the program ends (stage 5.3). Left to the end
/// of the thread, it is closed after DuckDB's own state of the thread is
/// gone, and reads freed memory: the heap was found corrupted at the exit.
pub fn close() {
    ENGINE.with(|x| drop(x.borrow_mut().take()));
}

/// A new case: the cards of the stores before are dropped.
pub fn reset() {
    let _ = engine(|g| g.db.execute_batch(CARDS).map_err(e));
}

pub struct Fast {
    kernel: Kernel,
    id: i64,
    zone: i64,
    /// The answers of the cards already asked: the same question, the same answer.
    asked: std::cell::RefCell<HashMap<(Rc<str>, String, i64, i64, bool), Vec<usize>>>,
}

/// One card: a fact in force over a range of valid time, as known over a
/// range of recorded time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub fact: usize,
    pub from: i64,
    pub until: i64,
}

const ENDLESS: i64 = i64::MAX;

fn root(facts: &[Fact], mut f: usize) -> usize {
    while facts[f].kind == "correction" {
        match facts[f].target {
            Some(t) => f = t,
            None => break,
        }
    }
    f
}

/// The cards of one property of one entity, in one mode (one value, or
/// many), for one state of knowledge: the facts known.
fn in_force(facts: &[Fact], known: &[(usize, i64, i64)], many: bool) -> Vec<Card> {
    let discards = |k: &str| k == "correction" || (k == "retraction" && !fault(42));
    let discarded: HashSet<usize> = known.iter().filter(|(f, ..)| discards(&facts[*f].kind)).filter_map(|(f, ..)| facts[*f].target).collect();
    let live: Vec<&(usize, i64, i64)> = known.iter().filter(|(f, ..)| !discarded.contains(f)).collect();
    let mut out = Vec::new();
    if !many {
        // a timeline: each value holds until a later step of the timeline
        let steps: Vec<&&(usize, i64, i64)> =
            live.iter().filter(|(f, ..)| is_value_kind(&facts[*f].kind) || facts[*f].kind == "ending").collect();
        for &&&(f, v, r) in &steps {
            if !is_value_kind(&facts[f].kind) {
                continue;
            }
            let later = |g: &(usize, i64, i64)| if fault(41) { g.1 > v } else { (g.1, g.2) > (v, r) };
            let until = steps.iter().filter(|g| later(g)).map(|g| g.1).min().unwrap_or(ENDLESS);
            if v < until {
                out.push(Card { fact: f, from: v, until });
            }
        }
        return out;
    }
    // many values: each holds until a replacement or an ending of it
    for &&(f, v, _) in &live {
        if !is_value_kind(&facts[f].kind) {
            continue;
        }
        let origin = root(facts, f);
        let until = live
            .iter()
            .filter(|(g, ..)| {
                let o = root(facts, *g);
                matches!(facts[o].kind.as_str(), "replacement" | "ending") && facts[o].target.map(|t| root(facts, t)) == Some(origin)
            })
            .map(|g| g.1)
            .min()
            .unwrap_or(ENDLESS);
        if v < until {
            out.push(Card { fact: f, from: v, until });
        }
    }
    out
}

/// Every card of the store: per property of an entity, per mode, the
/// states of knowledge in order of recorded time; a card known in
/// consecutive states is one row.
pub fn cards_of(facts: &[Fact], zone: i64) -> Vec<(Rc<str>, String, bool, Card, i64, i64)> {
    let mut groups: Vec<((Rc<str>, String), Vec<(usize, i64, i64)>)> = Vec::new();
    let mut at: HashMap<(Rc<str>, String), usize> = HashMap::new();
    for (i, f) in facts.iter().enumerate() {
        let key = (f.entity.clone(), f.prop.clone());
        let n = *at.entry(key.clone()).or_insert_with(|| {
            groups.push((key, Vec::new()));
            groups.len() - 1
        });
        groups[n].1.push((i, instant_of(&f.valid, zone).us as i64, f.recorded.us as i64));
    }
    let mut rows = Vec::new();
    for ((entity, prop), members) in groups {
        let mut times: Vec<i64> = members.iter().map(|m| m.2).collect();
        times.sort();
        times.dedup();
        for many in [false, true] {
            let mut open: HashMap<Card, i64> = HashMap::new();
            for (i, &r) in times.iter().enumerate() {
                let known: Vec<(usize, i64, i64)> = members.iter().copied().filter(|m| m.2 <= r).collect();
                let now: HashSet<Card> = in_force(facts, &known, many).into_iter().collect();
                let closed: Vec<Card> = open.keys().filter(|c| !now.contains(*c)).cloned().collect();
                for c in closed {
                    let from = open.remove(&c).unwrap();
                    rows.push((entity.clone(), prop.clone(), many, c, from, r));
                }
                for c in now {
                    open.entry(c).or_insert(r);
                }
                let _ = i;
            }
            for (c, from) in open {
                rows.push((entity.clone(), prop.clone(), many, c, from, ENDLESS));
            }
        }
    }
    rows
}

impl Fast {
    pub fn new(kernel: Kernel, store: &Store) -> K<Fast> {
        let id = engine(|g| {
            g.next += 1;
            let id = g.next;
            let mut app = g.db.appender("card").map_err(e)?;
            for (entity, prop, many, c, from, until) in cards_of(&store.facts, store.zone) {
                let f = &store.facts[c.fact];
                app.append_row(params![
                    id,
                    entity.to_string(),
                    prop,
                    many,
                    c.fact as i64,
                    instant_of(&f.valid, store.zone).us as i64,
                    f.recorded.us as i64,
                    c.from,
                    c.until,
                    from,
                    until
                ])
                .map_err(e)?;
            }
            app.flush().map_err(e)?;
            Ok(id)
        })?;
        Ok(Fast { kernel, id, zone: store.zone, asked: Default::default() })
    }

    /// Through the per-entity index: the facts of the property, read from
    /// SQLite, and the reading of 01 §2.5 over them.
    fn by_index(&self, store: &Store, entity: &str, prop: &str, t: i64, r: i128, single: bool) -> K<Vec<usize>> {
        let rows = self.kernel.group(entity, prop, r)?;
        let known: Vec<&Row> = rows.iter().filter(|x| x.known).collect();
        let discarded: HashSet<usize> =
            known.iter().filter(|x| matches!(x.kind.as_str(), "correction" | "retraction")).filter_map(|x| x.target).collect();
        let remaining: Vec<&Row> = known.into_iter().filter(|x| !discarded.contains(&x.pos) && x.valid <= t).collect();
        if single {
            let timeline: Vec<&Row> = remaining.into_iter().filter(|x| is_value_kind(&x.kind) || x.kind == "ending").collect();
            let latest = match timeline.iter().map(|x| (x.valid, x.recorded)).max() {
                Some(l) => l,
                None => return Ok(vec![]),
            };
            return Ok(timeline.into_iter().filter(|x| (x.valid, x.recorded) == latest && is_value_kind(&x.kind)).map(|x| x.pos).collect());
        }
        let facts = &store.facts;
        let mut ended = HashSet::new();
        for g in &remaining {
            let o = root(facts, g.pos);
            if matches!(facts[o].kind.as_str(), "replacement" | "ending") {
                if let Some(tg) = facts[o].target {
                    ended.insert(root(facts, tg));
                }
            }
        }
        let mut out: Vec<&Row> = remaining.into_iter().filter(|x| is_value_kind(&x.kind) && !ended.contains(&root(facts, x.pos))).collect();
        out.sort_by_key(|x| (x.valid, x.recorded, x.pos));
        Ok(out.into_iter().map(|x| x.pos).collect())
    }

    /// Through the two-range cards: a range filter in DuckDB.
    fn by_cards(&self, entity: &str, prop: &str, t: i64, r: i128, single: bool) -> K<Vec<usize>> {
        let r = r.clamp(i64::MIN as i128, i64::MAX as i128 - 1) as i64;
        let mut out: Vec<(i64, i64, i64)> = engine(|g| {
            let mut q = g
                .db
                .prepare_cached(
                    "SELECT fact, vkey, rkey FROM card WHERE store = ? AND entity = ? AND prop = ? AND many = ?
                     AND valid_from <= ? AND ? < valid_until AND known_from <= ? AND ? < known_until",
                )
                .map_err(e)?;
            let mut rows = q.query(params![self.id, entity, prop, !single, t, t, r, r]).map_err(e)?;
            let mut out = Vec::new();
            while let Some(x) = rows.next().map_err(e)? {
                out.push((x.get(0).map_err(e)?, x.get(1).map_err(e)?, x.get(2).map_err(e)?));
            }
            Ok(out)
        })?;
        if single {
            out.sort_by_key(|x| x.0);
        } else {
            out.sort_by_key(|x| (x.1, x.2, x.0));
        }
        Ok(out.into_iter().map(|x| x.0 as usize).collect())
    }

    /// The facts valid at T as known at R, by both fast paths, each set
    /// against the slow path; the latest knowledge served by the index, the
    /// past by the cards.
    pub fn valid_facts(&self, store: &Store, entity: &Rc<str>, prop: &str, t: &Value, r: Instant, single: bool, slow: &[usize]) -> Vec<usize> {
        let tk = instant_of(t, self.zone).us as i64;
        let what = |path: &str| format!("{path} answers other than the facts: {entity} {prop} at {} as known at {}", tk, r.us);
        count(|c| c.reads += 1);
        let index = match self.by_index(store, entity, prop, tk, r.us, single) {
            Ok(x) => x,
            Err(x) => {
                note(format!("the per-entity index failed: {x}"));
                slow.to_vec()
            }
        };
        if index != slow {
            note(what("the per-entity index"));
        }
        let question = (entity.clone(), prop.to_string(), tk, r.us.clamp(i64::MIN as i128, i64::MAX as i128) as i64, single);
        let known = self.asked.borrow().get(&question).cloned();
        let cards = match known.map(Ok).unwrap_or_else(|| self.by_cards(entity, prop, tk, r.us, single)) {
            Ok(x) => {
                self.asked.borrow_mut().insert(question, x.clone());
                x
            }
            Err(x) => {
                note(format!("the cards failed: {x}"));
                slow.to_vec()
            }
        };
        if cards != slow {
            note(what("the two-range cards"));
        }
        if r.us >= store.latest {
            index
        } else {
            count(|c| c.past += 1);
            cards
        }
    }
}

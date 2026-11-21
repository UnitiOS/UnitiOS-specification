//! The store that runs on (step 5, stage 5.3): the facts on storage — the
//! kernel of step 4, kept between runs — read through caches in memory.
//! Nothing is rebuilt per action: an action's facts wait in memory until
//! their group is written, and every view of the store (before an action,
//! after it) is the same store cut at a position.
//!
//! "Which facts are valid at T, as known at R" is read from the facts of
//! one property of one entity, as the per-entity index holds them (the fast
//! path of step 4, `Fast::by_index`); rung 3 of the judge sets it against
//! the slow path straight from the facts.

use crate::json::parse;
use crate::kernel::{decode, Kernel, Written};
use crate::store::{is_value_kind, Action, Fact};
use crate::value::*;
use rusqlite::params;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

type K<T> = Result<T, String>;

fn e<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

/// One fact of a property of an entity, without its value.
#[derive(Clone, Debug)]
pub struct Row {
    pub pos: usize,
    pub valid: i128,
    pub recorded: i128,
    pub kind: Rc<str>,
    pub target: Option<usize>,
}

/// How many facts and lists the caches hold before they are emptied.
const CACHE_FACTS: usize = 1_000_000;
const CACHE_LISTS: usize = 500_000;

pub struct Live {
    pub zone: i64,
    pub kernel: RefCell<Kernel>,
    /// Facts written to storage; those after wait in `pending`.
    committed: Cell<usize>,
    pending: RefCell<Vec<Rc<Fact>>>,
    /// The actions accepted and not yet written: the group.
    group: RefCell<Vec<Written>>,
    actions: Cell<usize>,
    facts: RefCell<HashMap<usize, Rc<Fact>>>,
    pairs: RefCell<HashMap<(Rc<str>, Rc<str>), Rc<Vec<Row>>>>,
    referring: RefCell<HashMap<(Rc<str>, Rc<str>), Rc<Vec<(Rc<str>, usize)>>>>,
    /// The latest recorded time of any fact.
    pub latest: Cell<i128>,
    /// Who read what (stage 5.3): per entity whose facts were read — or
    /// that others refer to — the constraints and entities whose result
    /// read them. A later action that touches the entity checks them again.
    readers: RefCell<HashMap<Rc<str>, Vec<(u32, Rc<str>)>>>,
    /// Constraints read through every entity's types.
    readers_of_types: RefCell<Vec<(u32, Rc<str>)>>,
    names: RefCell<HashSet<Rc<str>>>,
    texts: RefCell<HashSet<Rc<str>>>,
    pub stats: RefCell<Stats>,
    /// The facts accepted: written, and waiting in the group.
    accepted: Cell<usize>,
    /// The kept timelines (agg.rs).
    pub aggs: crate::agg::Aggs,
    /// The two-range cards, kept per group (none: not kept).
    pub cards: Option<Cards>,
}

#[derive(Default, Debug)]
pub struct Stats {
    pub fact_loads: usize,
    pub pair_loads: usize,
    pub referring_loads: usize,
    pub groups: usize,
}

impl Live {
    pub fn new(kernel: Kernel, zone: i64) -> K<Live> {
        let latest: Option<i64> = kernel.db.query_row("SELECT max(recorded_us) FROM action", [], |r| r.get(0)).map_err(e)?;
        let (facts, actions) = (kernel.facts, kernel.actions);
        Ok(Live {
            zone,
            kernel: RefCell::new(kernel),
            committed: Cell::new(facts),
            pending: RefCell::new(vec![]),
            group: RefCell::new(vec![]),
            actions: Cell::new(actions),
            facts: Default::default(),
            pairs: Default::default(),
            referring: Default::default(),
            latest: Cell::new(latest.map(|x| x as i128).unwrap_or(i128::MIN)),
            readers: Default::default(),
            readers_of_types: Default::default(),
            names: Default::default(),
            texts: Default::default(),
            stats: Default::default(),
            accepted: Cell::new(facts),
            aggs: Default::default(),
            cards: None,
        })
    }

    /// One shared copy of each entity's name.
    pub fn name(&self, x: &str) -> Rc<str> {
        let mut n = self.names.borrow_mut();
        if let Some(v) = n.get(x) {
            return v.clone();
        }
        let v: Rc<str> = Rc::from(x);
        n.insert(v.clone());
        v
    }

    fn text(&self, x: &str) -> Rc<str> {
        let mut n = self.texts.borrow_mut();
        if let Some(v) = n.get(x) {
            return v.clone();
        }
        let v: Rc<str> = Rc::from(x);
        n.insert(v.clone());
        v
    }

    /// Every fact, those waiting included.
    pub fn len(&self) -> usize {
        self.committed.get() + self.pending.borrow().len()
    }

    pub fn actions(&self) -> usize {
        self.actions.get()
    }

    /// The facts accepted; those after are an action being checked.
    pub fn accepted(&self) -> usize {
        self.accepted.get()
    }

    // --- Reading ---------------------------------------------------------------------

    pub fn fact(&self, pos: usize) -> Rc<Fact> {
        let c = self.committed.get();
        if pos >= c {
            return self.pending.borrow()[pos - c].clone();
        }
        if let Some(f) = self.facts.borrow().get(&pos) {
            return f.clone();
        }
        let f = Rc::new(self.load_fact(pos).unwrap_or_else(|x| panic!("fact {pos} could not be read: {x}")));
        let mut cache = self.facts.borrow_mut();
        if cache.len() >= CACHE_FACTS {
            cache.clear();
        }
        cache.insert(pos, f.clone());
        f
    }

    fn load_fact(&self, pos: usize) -> K<Fact> {
        self.stats.borrow_mut().fact_loads += 1;
        let k = self.kernel.borrow();
        let mut q = k
            .db
            .prepare_cached(
                "SELECT f.entity, f.prop, f.valid, f.action, f.kind, f.target, f.label, v.enc, a.recorded
                 FROM fact f JOIN value v ON v.ref = f.ref JOIN action a ON a.pos = f.action WHERE f.pos = ?1",
            )
            .map_err(e)?;
        q.query_row(params![pos as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
            ))
        })
        .map_err(e)
        .and_then(|(entity, prop, valid, action, kind, target, label, enc, recorded)| {
            let rec = parse(&recorded)?;
            let a = rec.as_arr().ok_or("a recorded time")?;
            let recorded = Instant {
                us: a[0].as_str().ok_or("us")?.parse::<i128>().map_err(e)?,
                off: a[1].as_str().ok_or("off")?.parse::<i64>().map_err(e)?,
            };
            Ok(Fact {
                entity: self.name(&entity),
                prop,
                value: decode(&parse(&enc)?)?,
                valid: decode(&parse(&valid)?)?,
                recorded,
                kind,
                target: target.map(|t| t as usize),
                label,
                order: pos + 1,
                action: action as usize,
            })
        })
    }

    fn row_of(&self, f: &Fact, pos: usize) -> Row {
        Row {
            pos,
            valid: crate::ops::instant_of(&f.valid, self.zone).us,
            recorded: f.recorded.us,
            kind: self.text(&f.kind),
            target: f.target,
        }
    }

    /// The facts of a property of an entity, by position: written and waiting.
    pub fn rows(&self, entity: &Rc<str>, prop: &str) -> Rc<Vec<Row>> {
        let key = (entity.clone(), self.text(prop));
        if let Some(r) = self.pairs.borrow().get(&key) {
            return r.clone();
        }
        self.stats.borrow_mut().pair_loads += 1;
        let mut out = Vec::new();
        {
            let k = self.kernel.borrow();
            let mut q = k
                .db
                .prepare_cached(
                    "SELECT f.pos, f.valid_key, a.recorded_us, f.kind, f.target
                     FROM fact f INDEXED BY per_entity JOIN action a ON a.pos = f.action
                     WHERE f.entity = ?1 AND f.prop = ?2",
                )
                .expect("the per-entity index");
            let mut rows = q.query(params![entity.as_ref(), prop]).expect("the per-entity index");
            while let Some(x) = rows.next().expect("a row of the per-entity index") {
                let kind: String = x.get(3).unwrap();
                out.push(Row {
                    pos: x.get::<_, i64>(0).unwrap() as usize,
                    valid: x.get::<_, i64>(1).unwrap() as i128,
                    recorded: x.get::<_, i64>(2).unwrap() as i128,
                    kind: self.text(&kind),
                    target: x.get::<_, Option<i64>>(4).unwrap().map(|t| t as usize),
                });
            }
        }
        let c = self.committed.get();
        for (i, f) in self.pending.borrow().iter().enumerate() {
            if f.entity == *entity && f.prop == prop {
                out.push(self.row_of(f, c + i));
            }
        }
        out.sort_by_key(|r| r.pos);
        if out.windows(2).any(|w| w[0].pos == w[1].pos) {
            panic!("{entity}.{prop}: a fact read twice, from storage and from those waiting");
        }
        let out = Rc::new(out);
        let mut cache = self.pairs.borrow_mut();
        if cache.len() >= CACHE_LISTS {
            cache.clear();
        }
        cache.insert(key, out.clone());
        out
    }

    pub fn positions(&self, entity: &Rc<str>, prop: &str, limit: usize) -> Vec<usize> {
        self.rows(entity, prop).iter().map(|r| r.pos).filter(|&p| p < limit).collect()
    }

    /// The entities with a fact of `prop` whose value is `target`, each once,
    /// in the order of its first such fact.
    pub fn refs(&self, prop: &str, target: &Rc<str>, limit: usize) -> Vec<Rc<str>> {
        let key = (self.text(prop), target.clone());
        let list = match self.referring.borrow().get(&key) {
            Some(r) => Some(r.clone()),
            None => None,
        };
        let list = match list {
            Some(l) => l,
            None => {
                self.stats.borrow_mut().referring_loads += 1;
                let mut out: Vec<(Rc<str>, usize)> = Vec::new();
                {
                    let k = self.kernel.borrow();
                    let mut q = k
                        .db
                        .prepare_cached("SELECT entity, pos FROM refs WHERE prop = ?1 AND target = ?2 ORDER BY pos")
                        .expect("who refers to whom");
                    let mut rows = q.query(params![prop, target.as_ref()]).expect("who refers to whom");
                    while let Some(x) = rows.next().expect("a row of who refers to whom") {
                        let entity: String = x.get(0).unwrap();
                        out.push((self.name(&entity), x.get::<_, i64>(1).unwrap() as usize));
                    }
                }
                let c = self.committed.get();
                for (i, f) in self.pending.borrow().iter().enumerate() {
                    if f.prop == prop && matches!(&f.value, Value::Entity(x) if x == target) {
                        out.push((f.entity.clone(), c + i));
                    }
                }
                let out = Rc::new(out);
                let mut cache = self.referring.borrow_mut();
                if cache.len() >= CACHE_LISTS {
                    cache.clear();
                }
                cache.insert(key, out.clone());
                out
            }
        };
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for (x, pos) in list.iter() {
            if *pos < limit && seen.insert(x.clone()) {
                out.push(x.clone());
            }
        }
        if fault(46) {
            out.pop();
        }
        out
    }

    /// Every entity with a type fact, in the order of its first one.
    pub fn typed(&self, limit: usize) -> Vec<Rc<str>> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        {
            let k = self.kernel.borrow();
            let mut q = k.db.prepare_cached("SELECT entity FROM fact WHERE prop = ?1 ORDER BY pos").expect("the types");
            let mut rows = q.query(params![crate::store::TYPE_PROPERTY]).expect("the types");
            while let Some(x) = rows.next().expect("a type") {
                let entity: String = x.get(0).unwrap();
                let n = self.name(&entity);
                if seen.insert(n.clone()) {
                    out.push(n);
                }
            }
        }
        let c = self.committed.get();
        for (i, f) in self.pending.borrow().iter().enumerate() {
            if c + i < limit && f.prop == crate::store::TYPE_PROPERTY && seen.insert(f.entity.clone()) {
                out.push(f.entity.clone());
            }
        }
        out
    }

    /// The facts valid at T, as known at R (01 §2.5), read from the facts
    /// of the property as the per-entity index holds them.
    pub fn valid_facts(&self, entity: &Rc<str>, prop: &str, t: i128, r: i128, single: bool, limit: usize) -> Vec<usize> {
        let rows = self.rows(entity, prop);
        let at: HashMap<usize, &Row> = rows.iter().map(|x| (x.pos, x)).collect();
        let known: Vec<&Row> = rows.iter().filter(|x| x.pos < limit && x.recorded <= r).collect();
        let discarded: HashSet<usize> = known
            .iter()
            .filter(|x| matches!(&*x.kind, "correction" | "retraction"))
            .filter(|x| !(fault(47) && &*x.kind == "retraction"))
            .filter_map(|x| x.target)
            .collect();
        let remaining: Vec<&Row> = known.into_iter().filter(|x| !discarded.contains(&x.pos) && x.valid <= t).collect();
        if single {
            let timeline: Vec<&Row> = remaining.into_iter().filter(|x| is_value_kind(&x.kind) || &*x.kind == "ending").collect();
            let latest = match timeline.iter().map(|x| (x.valid, x.recorded)).max() {
                Some(l) => l,
                None => return vec![],
            };
            return timeline.into_iter().filter(|x| (x.valid, x.recorded) == latest && is_value_kind(&x.kind)).map(|x| x.pos).collect();
        }
        let root = |mut p: usize| -> usize {
            while let Some(x) = at.get(&p) {
                match (&*x.kind, x.target) {
                    ("correction", Some(t)) => p = t,
                    _ => break,
                }
            }
            p
        };
        let mut ended = HashSet::new();
        for g in &remaining {
            let o = root(g.pos);
            if let Some(x) = at.get(&o) {
                if matches!(&*x.kind, "replacement" | "ending") {
                    if let Some(tg) = x.target {
                        ended.insert(root(tg));
                    }
                }
            }
        }
        let mut out: Vec<&Row> = remaining.into_iter().filter(|x| is_value_kind(&x.kind) && !ended.contains(&root(x.pos))).collect();
        out.sort_by_key(|x| (x.valid, x.recorded, x.pos));
        out.into_iter().map(|x| x.pos).collect()
    }

    pub fn is_redacted(&self, f: usize, r: i128, limit: usize) -> bool {
        let x = self.fact(f);
        self.rows(&x.entity, &x.prop).iter().any(|g| g.pos < limit && g.target == Some(f) && &*g.kind == "redaction" && g.recorded <= r)
    }

    /// Every fact of an entity, by position.
    pub fn positions_of_entity(&self, entity: &Rc<str>, limit: usize) -> Vec<usize> {
        let mut out = Vec::new();
        {
            let k = self.kernel.borrow();
            let mut q = k.db.prepare_cached("SELECT pos FROM fact WHERE entity = ?1").expect("the per-entity index");
            let mut rows = q.query(params![entity.as_ref()]).expect("the per-entity index");
            while let Some(x) = rows.next().expect("a row") {
                out.push(x.get::<_, i64>(0).unwrap() as usize);
            }
        }
        let c = self.committed.get();
        for (i, f) in self.pending.borrow().iter().enumerate() {
            if f.entity == *entity {
                out.push(c + i);
            }
        }
        out.retain(|&p| p < limit);
        out.sort();
        out
    }

    /// The valid times of the facts of a property of an entity, known at R.
    pub fn valid_times(&self, entity: &Rc<str>, prop: &str, r: i128, limit: usize) -> Vec<(i128, usize)> {
        self.rows(entity, prop).iter().filter(|x| x.pos < limit && x.recorded <= r).map(|x| (x.valid, x.pos)).collect()
    }

    // --- Writing -----------------------------------------------------------------------

    /// An action's facts, waiting: seen by the views after it, not yet written.
    pub fn stage(&self, facts: Vec<Fact>) {
        let c = self.committed.get();
        for f in facts {
            let pos = self.len();
            debug_assert_eq!(f.order, pos + 1);
            let row = self.row_of(&f, pos);
            let f = Rc::new(f);
            if let Some(list) = self.pairs.borrow_mut().get_mut(&(f.entity.clone(), self.text(&f.prop))) {
                Rc::make_mut(list).push(row);
            }
            if let Value::Entity(x) = &f.value {
                if let Some(list) = self.referring.borrow_mut().get_mut(&(self.text(&f.prop), x.clone())) {
                    Rc::make_mut(list).push((f.entity.clone(), pos));
                }
            }
            self.pending.borrow_mut().push(f);
        }
        let _ = c;
    }

    /// The facts of a rejected action, taken back: those from `n` on.
    pub fn unstage(&self, n: usize) {
        self.aggs.overlay.borrow_mut().clear();
        let gone: Vec<Rc<Fact>> = {
            let mut p = self.pending.borrow_mut();
            let keep = n - self.committed.get();
            p.split_off(keep)
        };
        for f in gone {
            if let Some(list) = self.pairs.borrow_mut().get_mut(&(f.entity.clone(), self.text(&f.prop))) {
                Rc::make_mut(list).retain(|r| r.pos < n);
            }
            if let Value::Entity(x) = &f.value {
                if let Some(list) = self.referring.borrow_mut().get_mut(&(self.text(&f.prop), x.clone())) {
                    Rc::make_mut(list).retain(|r| r.1 < n);
                }
            }
        }
    }

    /// An accepted action joins the group; its facts are those staged from `n`.
    pub fn accept(&self, action: Action, n: usize) {
        let facts: Vec<Fact> = self.pending.borrow()[n - self.committed.get()..].iter().map(|f| (**f).clone()).collect();
        self.accepted.set(self.len());
        let mut touched: Vec<Rc<str>> = Vec::new();
        let mut refs = Vec::new();
        for f in &facts {
            if !touched.contains(&f.entity) {
                touched.push(f.entity.clone());
            }
            if let Value::Entity(x) = &f.value {
                refs.push((f.prop.clone(), x.clone(), f.entity.clone()));
            }
        }
        let mut timelines: Vec<(usize, Rc<str>)> = Vec::new();
        for c in &touched {
            for t in self.timelines_of(c, self.len()) {
                if !timelines.contains(&t) {
                    timelines.push(t);
                }
            }
        }
        let _ = refs;
        self.aggs.accept(&timelines, self.len());
        if action.recorded.us > self.latest.get() {
            self.latest.set(action.recorded.us);
        }
        self.group.borrow_mut().push(Written { action, facts });
        self.actions.set(self.actions.get() + 1);
    }

    /// The group written by the single writer: one wait for the journal.
    pub fn write_group(&self) -> K<usize> {
        let group = std::mem::take(&mut *self.group.borrow_mut());
        if group.is_empty() {
            return Ok(0);
        }
        let n: usize = group.iter().map(|w| w.facts.len()).sum();
        let c = self.committed.get();
        self.kernel.borrow_mut().write_group(&group)?;
        if fault(57) {
            self.keep_cards(&group, c)?; // fault 57: the cards kept while the group's facts are both written and waiting
        }
        let written: Vec<Rc<Fact>> = self.pending.borrow_mut().drain(..n).collect();
        {
            let mut cache = self.facts.borrow_mut();
            if cache.len() + written.len() >= CACHE_FACTS {
                cache.clear();
            }
            for (i, f) in written.into_iter().enumerate() {
                cache.insert(c + i, f);
            }
        }
        self.committed.set(c + n);
        if !fault(57) {
            // the facts are read from storage alone now
            self.keep_cards(&group, c)?;
        }
        self.stats.borrow_mut().groups += 1;
        Ok(group.len())
    }

    /// The kept timelines an entity is a member of, or was: those of the
    /// entities its facts name, through the property of a timeline.
    pub fn timelines_of(&self, c: &Rc<str>, limit: usize) -> Vec<(usize, Rc<str>)> {
        let sites: Vec<(usize, String)> = self.aggs.sites.borrow().iter().map(|(s, (p, _))| (*s, p.clone())).collect();
        let mut out = Vec::new();
        for (s, p) in sites {
            for r in self.rows(c, &p).iter().filter(|r| r.pos < limit) {
                if let Value::Entity(x) = &self.fact(r.pos).value {
                    if !out.contains(&(s, x.clone())) {
                        out.push((s, x.clone()));
                    }
                }
            }
        }
        out
    }

    // --- Who read what -------------------------------------------------------------------

    pub fn read_by(&self, key: &Rc<str>, rule: u32, h: &Rc<str>) {
        if key == h {
            return; // an entity whose facts an action touches is checked again anyway
        }
        let mut r = self.readers.borrow_mut();
        let list = r.entry(key.clone()).or_default();
        if !list.iter().any(|(a, b)| *a == rule && b == h) {
            list.push((rule, h.clone()));
        }
    }

    pub fn read_by_types(&self, rule: u32, h: &Rc<str>) {
        let mut r = self.readers_of_types.borrow_mut();
        if !r.iter().any(|(a, b)| *a == rule && b == h) {
            r.push((rule, h.clone()));
        }
    }

    pub fn readers(&self, key: &Rc<str>) -> Vec<(u32, Rc<str>)> {
        if fault(48) {
            return vec![];
        }
        self.readers.borrow().get(key).cloned().unwrap_or_default()
    }

    pub fn readers_of_types(&self) -> Vec<(u32, Rc<str>)> {
        self.readers_of_types.borrow().clone()
    }

    pub fn cache_sizes(&self) -> (usize, usize, usize, usize) {
        (self.facts.borrow().len(), self.pairs.borrow().len(), self.referring.borrow().len(), self.readers.borrow().len())
    }
}

// --- The two-range cards, kept per action (stage 5.3) ------------------------------------

/// One card as kept: the fact, its valid range, and its known range.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CardKey {
    pub entity: Rc<str>,
    pub prop: Rc<str>,
    pub many: bool,
    pub fact: usize,
    pub from: i64,
    pub until: i64,
}

pub const ENDLESS: i64 = i64::MAX;

/// The cards of one property of one entity in one mode, for the facts
/// known: built here from the rows, apart from step 4's construction
/// (fast.rs), which rung 3 sets them against.
pub fn cards_of_rows(rows: &[&Row], many: bool) -> Vec<(usize, i64, i64)> {
    let at: HashMap<usize, &Row> = rows.iter().map(|x| (x.pos, *x)).collect();
    let discards = |k: &str| k == "retraction" || (k == "correction" && !fault(53)); // fault 53: a correction keeps what it corrects
    let discarded: HashSet<usize> = rows.iter().filter(|x| discards(&x.kind)).filter_map(|x| x.target).collect();
    let live: Vec<&Row> = rows.iter().copied().filter(|x| !discarded.contains(&x.pos)).collect();
    let key = |x: &Row| (x.valid as i64, x.recorded as i64);
    let mut out = Vec::new();
    if !many {
        let mut steps: Vec<&Row> = live.iter().copied().filter(|x| is_value_kind(&x.kind) || &*x.kind == "ending").collect();
        steps.sort_by_key(|x| (key(x), x.pos));
        for x in &steps {
            if !is_value_kind(&x.kind) {
                continue;
            }
            // each value holds until a later step of the timeline
            let until = steps.iter().filter(|y| key(y) > key(x)).map(|y| y.valid as i64).min().unwrap_or(ENDLESS);
            if (x.valid as i64) < until {
                out.push((x.pos, x.valid as i64, until));
            }
        }
        out.sort();
        return out;
    }
    let root = |mut p: usize| -> usize {
        while let Some(x) = at.get(&p) {
            match (&*x.kind, x.target) {
                ("correction", Some(t)) => p = t,
                _ => break,
            }
        }
        p
    };
    let mut ends: HashMap<usize, i64> = HashMap::new();
    for g in &live {
        let o = root(g.pos);
        if let Some(x) = at.get(&o) {
            if matches!(&*x.kind, "replacement" | "ending") {
                if let Some(t) = x.target {
                    let e = ends.entry(root(t)).or_insert(ENDLESS);
                    *e = (*e).min(g.valid as i64);
                }
            }
        }
    }
    for x in &live {
        if !is_value_kind(&x.kind) {
            continue;
        }
        let until = ends.get(&root(x.pos)).copied().unwrap_or(ENDLESS);
        if (x.valid as i64) < until {
            out.push((x.pos, x.valid as i64, until));
        }
    }
    out.sort();
    out
}

pub struct Cards {
    pub db: duckdb::Connection,
}

impl Cards {
    pub fn open(dir: &std::path::Path) -> K<Cards> {
        let config = duckdb::Config::default().threads(1).map_err(e)?.max_memory("1GB").map_err(e)?;
        let db = duckdb::Connection::open_with_flags(dir.join("cards.duckdb"), config).map_err(e)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS card(entity VARCHAR, prop VARCHAR, many BOOLEAN, fact BIGINT,
                vkey BIGINT, rkey BIGINT, valid_from BIGINT, valid_until BIGINT, known_from BIGINT, known_until BIGINT);",
        )
        .map_err(e)?;
        Ok(Cards { db })
    }
}

impl Live {
    /// The cards of a group, kept: per action in order, per property of an
    /// entity it touches, the cards in force before and after it; those
    /// gone are closed at its recorded time (or dropped, if opened at that
    /// same time), those new are opened.
    pub fn keep_cards(&self, group: &[Written], first_fact: usize) -> K<()> {
        let cards = match &self.cards {
            Some(c) => c,
            None => return Ok(()),
        };
        type Key = CardKey;
        let mut new_rows: Vec<(Key, i64, i64, i64, i64)> = Vec::new(); // key, vkey, rkey, known_from, known_until
        let mut opened: HashMap<Key, usize> = HashMap::new();
        let mut closes: Vec<(Key, i64)> = Vec::new();
        let mut pos = first_fact;
        for w in group {
            let first = pos;
            pos += w.facts.len();
            let r = w.action.recorded.us as i64;
            let mut pairs: Vec<(Rc<str>, Rc<str>)> = Vec::new();
            for f in &w.facts {
                let k = (f.entity.clone(), self.text(&f.prop));
                if !pairs.contains(&k) {
                    pairs.push(k);
                }
            }
            for (entity, prop) in pairs {
                let rows = self.rows(&entity, &prop);
                let before: Vec<&Row> = rows.iter().filter(|x| x.pos < first).collect();
                let after: Vec<&Row> = rows.iter().filter(|x| x.pos < pos).collect();
                for many in [false, true] {
                    let old: HashSet<(usize, i64, i64)> = cards_of_rows(&before, many).into_iter().collect();
                    let new: Vec<(usize, i64, i64)> = cards_of_rows(&after, many);
                    let key = |c: &(usize, i64, i64)| Key { entity: entity.clone(), prop: prop.clone(), many, fact: c.0, from: c.1, until: c.2 };
                    let mut old_sorted: Vec<&(usize, i64, i64)> = old.iter().collect();
                    old_sorted.sort();
                    for c in old_sorted {
                        if new.contains(c) {
                            continue;
                        }
                        let k = key(c);
                        match opened.remove(&k) {
                            Some(i) if new_rows[i].3 == r => new_rows[i].4 = i64::MIN, // opened and gone at one time
                            Some(i) => new_rows[i].4 = r,
                            None => closes.push((k, r)),
                        }
                    }
                    for c in &new {
                        if old.contains(c) {
                            continue;
                        }
                        let row = rows.iter().find(|x| x.pos == c.0).unwrap();
                        let k = key(c);
                        opened.insert(k.clone(), new_rows.len());
                        new_rows.push((k, row.valid as i64, row.recorded as i64, r, ENDLESS));
                    }
                }
            }
        }
        let db = &cards.db;
        db.execute_batch("BEGIN").map_err(e)?;
        {
            let mut del = db
                .prepare_cached(
                    "DELETE FROM card WHERE entity = ? AND prop = ? AND many = ? AND fact = ? AND valid_from = ? AND valid_until = ?
                     AND known_until = 9223372036854775807 AND known_from = ?",
                )
                .map_err(e)?;
            let mut upd = db
                .prepare_cached(
                    "UPDATE card SET known_until = ? WHERE entity = ? AND prop = ? AND many = ? AND fact = ? AND valid_from = ?
                     AND valid_until = ? AND known_until = 9223372036854775807",
                )
                .map_err(e)?;
            for (k, r) in &closes {
                let n = del
                    .execute(duckdb::params![k.entity.as_ref(), k.prop.as_ref(), k.many, k.fact as i64, k.from, k.until, r])
                    .map_err(e)?;
                if n == 0 && !fault(54) {
                    upd.execute(duckdb::params![r, k.entity.as_ref(), k.prop.as_ref(), k.many, k.fact as i64, k.from, k.until]).map_err(e)?;
                }
            }
            let mut app = db.appender("card").map_err(e)?;
            for (k, v, rk, from, until) in &new_rows {
                if *until == i64::MIN {
                    continue;
                }
                app.append_row(duckdb::params![k.entity.as_ref(), k.prop.as_ref(), k.many, k.fact as i64, v, rk, k.from, k.until, from, until])
                    .map_err(e)?;
            }
            app.flush().map_err(e)?;
        }
        db.execute_batch("COMMIT").map_err(e)?;
        Ok(())
    }
}

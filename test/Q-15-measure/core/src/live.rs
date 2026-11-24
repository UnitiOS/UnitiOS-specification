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
    /// Reads in bulk (stage 5.4, the heavy report): who refers to an
    /// entity read, the facts of the referring property and of the type of
    /// every entity found are read with it, in one query.
    pub bulk: Cell<bool>,
    /// Read in bulk: per entity found by who refers to whom, its group — the
    /// property and entity it refers to, all members, and the properties
    /// already read for all of them. A property of a member not yet read is
    /// read for the whole group in one query.
    groups: RefCell<HashMap<Rc<str>, Rc<Group>>>,
    /// How many facts and lists the caches hold before they are emptied.
    pub cache_facts: Cell<usize>,
    pub cache_lists: Cell<usize>,
    /// Step 6 (D-146): the facts in force at one (T, R) for a batch of
    /// entities, read from the two-range cards; none outside the report.
    pub at_cards: RefCell<Option<AtCards>>,
}

/// The facts in force at one (T, R), from the two-range cards, for a batch
/// of entities: every property of each, so a pair with no card in force has
/// no fact in force. Asked at another time, or of another entity, the
/// reading falls back to the per-entity index (counted).
pub struct AtCards {
    pub t: i128,
    pub r: i128,
    /// The property the members of the report's entities refer to them by.
    pub group: Rc<str>,
    pub entities: HashSet<Rc<str>>,
    /// (entity, property, many) → (fact, valid key, recorded key).
    pub inforce: HashMap<(Rc<str>, Rc<str>, bool), Vec<(usize, i64, i64)>>,
    /// The entity referred to → the entities whose fact of `group` in force names it.
    pub members: HashMap<Rc<str>, Vec<Rc<str>>>,
    /// The contents of the facts handed, made into facts when first read.
    pub raw: HashMap<usize, RawFact>,
    pub made: RefCell<HashMap<usize, Rc<Fact>>>,
    /// The facts redacted as known at R.
    pub redacted: std::sync::Arc<HashSet<usize>>,
    /// The (property, many) handed, when not every one is; another is read
    /// from the index. And those the evaluator asked for.
    pub projected: Option<HashSet<(Rc<str>, bool)>>,
    pub asked: RefCell<HashSet<(Rc<str>, bool)>>,
}

/// The contents of one fact, as the cards' copy hands them.
pub struct RawFact {
    pub entity: String,
    pub prop: String,
    pub valid: String,
    pub action: i64,
    pub kind: String,
    pub target: Option<i64>,
    pub label: Option<String>,
    pub enc: String,
    pub recorded: String,
}

/// Entities that refer to one entity by one property, read in bulk.
struct Group {
    prop: Rc<str>,
    target: Rc<str>,
    members: Vec<Rc<str>>,
    read: RefCell<HashSet<Rc<str>>>,
}

#[derive(Default, Debug)]
pub struct Stats {
    pub fact_loads: usize,
    pub pair_loads: usize,
    pub referring_loads: usize,
    pub groups: usize,
    /// The time spent keeping the cards, in ns (stage 5.4).
    pub cards_ns: u64,
    /// Reads in bulk: the queries, and the facts they brought.
    pub bulk_loads: usize,
    pub bulk_facts: usize,
    pub bulk_ns: u64,
    /// Step 6: readings answered from the cards, and those that fell back.
    pub card_served: usize,
    pub card_fallback: usize,
    /// Step 6: the time spent making the handed facts from their contents.
    pub card_make_ns: u64,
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
            bulk: Cell::new(false),
            groups: Default::default(),
            cache_facts: Cell::new(CACHE_FACTS),
            cache_lists: Cell::new(CACHE_LISTS),
            at_cards: RefCell::new(None),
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

    pub fn text(&self, x: &str) -> Rc<str> {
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
        if let Some(a) = self.at_cards.borrow().as_ref() {
            if let Some(f) = a.made.borrow().get(&pos) {
                return f.clone();
            }
            if let Some(x) = a.raw.get(&pos) {
                let t0 = std::time::Instant::now();
                let f = Rc::new(
                    self.make_fact(pos, &x.entity, x.prop.clone(), &x.valid, x.action, x.kind.clone(), x.target, x.label.clone(), &x.enc, &x.recorded)
                        .unwrap_or_else(|e| panic!("fact {pos} of the cards could not be made: {e}")),
                );
                a.made.borrow_mut().insert(pos, f.clone());
                self.stats.borrow_mut().card_make_ns += t0.elapsed().as_nanos() as u64;
                return f;
            }
        }
        if let Some(f) = self.facts.borrow().get(&pos) {
            return f.clone();
        }
        let f = Rc::new(self.load_fact(pos).unwrap_or_else(|x| panic!("fact {pos} could not be read: {x}")));
        let mut cache = self.facts.borrow_mut();
        if cache.len() >= self.cache_facts.get() {
            cache.clear();
            self.spill();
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
            self.make_fact(pos, &entity, prop, &valid, action, kind, target, label, &enc, &recorded)
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn make_fact(
        &self,
        pos: usize,
        entity: &str,
        prop: String,
        valid: &str,
        action: i64,
        kind: String,
        target: Option<i64>,
        label: Option<String>,
        enc: &str,
        recorded: &str,
    ) -> K<Fact> {
        let rec = parse(recorded)?;
        let a = rec.as_arr().ok_or("a recorded time")?;
        let recorded = Instant {
            us: a[0].as_str().ok_or("us")?.parse::<i128>().map_err(e)?,
            off: a[1].as_str().ok_or("off")?.parse::<i64>().map_err(e)?,
        };
        Ok(Fact {
            entity: self.name(entity),
            prop,
            value: decode(&parse(enc)?)?,
            valid: decode(&parse(valid)?)?,
            recorded,
            kind,
            target: target.map(|t| t as usize),
            label,
            order: pos + 1,
            action: action as usize,
        })
    }

    /// When a cache of facts or lists overflows in bulk reading (stage 5.5):
    /// who refers to whom and the groups read go too, so a group is read in
    /// bulk again, not its members one by one.
    fn spill(&self) {
        if self.bulk.get() {
            if let Ok(mut g) = self.groups.try_borrow_mut() {
                g.clear();
            }
            if let Ok(mut r) = self.referring.try_borrow_mut() {
                if !fault(64) {
                    r.clear();
                }
            }
        }
    }

    /// Who refers to `target` by `prop`, read in bulk: the facts of `prop`
    /// and of the type of every referring entity, with their values, in one
    /// query, into the caches. Only when nothing waits to be written, so a
    /// list in the cache is never short of a waiting fact.
    fn prefetch_referring(&self, prop: &str, target: &Rc<str>, members: Vec<Rc<str>>) -> K<()> {
        if !self.pending.borrow().is_empty() {
            return Ok(());
        }
        let g = Rc::new(Group { prop: self.text(prop), target: target.clone(), members, read: Default::default() });
        {
            let mut groups = self.groups.borrow_mut();
            if groups.len() + g.members.len() > self.cache_facts.get() {
                groups.clear();
            }
            for m in &g.members {
                groups.insert(m.clone(), g.clone());
            }
        }
        self.read_group(&g, prop)?;
        self.read_group(&g, crate::store::TYPE_PROPERTY)
    }

    /// One property of every member of a group, in one query, into the
    /// caches; a member without a fact of it gets an empty list.
    fn read_group(&self, g: &Group, wanted: &str) -> K<()> {
        let wanted = self.text(wanted);
        if !g.read.borrow_mut().insert(wanted.clone()) {
            return Ok(());
        }
        let (prop, target) = (&*g.prop, &g.target);
        let t0 = std::time::Instant::now();
        let mut seen = HashSet::new();
        let mut lists: HashMap<(Rc<str>, Rc<str>), Vec<Row>> = HashMap::new();
        let mut facts: Vec<(usize, Rc<Fact>)> = Vec::new();
        {
            let k = self.kernel.borrow();
            let mut q = k
                .db
                .prepare_cached(
                    "SELECT f.pos, f.entity, f.prop, f.valid_key, a.recorded_us, f.kind, f.target, f.valid, f.action, f.label, v.enc, a.recorded
                     FROM refs r JOIN fact f INDEXED BY per_entity ON f.entity = r.entity AND f.prop = ?3
                     JOIN action a ON a.pos = f.action JOIN value v ON v.ref = f.ref
                     WHERE r.prop = ?1 AND r.target = ?2",
                )
                .map_err(e)?;
            let mut rows = q.query(params![prop, target.as_ref(), wanted.as_ref()]).map_err(e)?;
            while let Some(x) = rows.next().map_err(e)? {
                let pos = x.get::<_, i64>(0).map_err(e)? as usize;
                if !seen.insert(pos) {
                    continue;
                }
                let entity: String = x.get(1).map_err(e)?;
                let p: String = x.get(2).map_err(e)?;
                let kind: String = x.get(5).map_err(e)?;
                let tg: Option<i64> = x.get(6).map_err(e)?;
                let name = self.name(&entity);
                lists.entry((name, self.text(&p))).or_default().push(Row {
                    pos,
                    valid: x.get::<_, i64>(3).map_err(e)? as i128,
                    recorded: x.get::<_, i64>(4).map_err(e)? as i128,
                    kind: self.text(&kind),
                    target: tg.map(|t| t as usize),
                });
                let valid: String = x.get(7).map_err(e)?;
                let enc: String = x.get(10).map_err(e)?;
                let recorded: String = x.get(11).map_err(e)?;
                let f = self.make_fact(pos, &entity, p, &valid, x.get(8).map_err(e)?, kind, tg, x.get(9).map_err(e)?, &enc, &recorded)?;
                facts.push((pos, Rc::new(f)));
            }
        }
        {
            let mut st = self.stats.borrow_mut();
            st.bulk_loads += 1;
            st.bulk_facts += facts.len();
        }
        {
            let mut cache = self.facts.borrow_mut();
            if cache.len() + facts.len() > self.cache_facts.get() {
                cache.clear();
                self.spill();
            }
            for (pos, f) in facts {
                cache.entry(pos).or_insert(f);
            }
        }
        for m in &g.members {
            lists.entry((m.clone(), wanted.clone())).or_default();
        }
        let mut cache = self.pairs.borrow_mut();
        if cache.len() + lists.len() > self.cache_lists.get() {
            cache.clear();
            self.spill();
        }
        for (key, mut list) in lists {
            if cache.contains_key(&key) {
                continue;
            }
            list.sort_by_key(|r| r.pos);
            cache.insert(key, Rc::new(list));
        }
        self.stats.borrow_mut().bulk_ns += t0.elapsed().as_nanos() as u64;
        Ok(())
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
        if self.bulk.get() && self.pending.borrow().is_empty() {
            let g = self.groups.borrow().get(entity).cloned();
            if let Some(g) = g {
                self.read_group(&g, prop).unwrap_or_else(|x| panic!("{entity}.{prop}, read in bulk: {x}"));
                if let Some(r) = self.pairs.borrow().get(&key) {
                    return r.clone();
                }
            }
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
        if cache.len() >= self.cache_lists.get() {
            cache.clear();
            self.spill();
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
        if let Some(a) = self.at_cards.borrow().as_ref() {
            if &*a.group == prop && a.entities.contains(target) {
                self.stats.borrow_mut().card_served += 1;
                let mut out = a.members.get(target).cloned().unwrap_or_default();
                if fault(46) {
                    out.pop();
                }
                return out;
            }
        }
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
                {
                    let mut cache = self.referring.borrow_mut();
                    if cache.len() >= self.cache_lists.get() {
                        cache.clear();
                    }
                    cache.insert(key, out.clone());
                }
                if self.bulk.get() {
                    let mut seen = HashSet::new();
                    let members: Vec<Rc<str>> = out.iter().filter(|(x, _)| seen.insert(x.clone())).map(|(x, _)| x.clone()).collect();
                    self.prefetch_referring(prop, target, members).unwrap_or_else(|x| panic!("who refers to {target}, read in bulk: {x}"));
                }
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
    /// The typed entities whose name starts with `first`, in the order they
    /// were typed, as far as the index holds them (stage 5.5: the heavy
    /// report lists its policies without holding every entity's name).
    pub fn typed_starting(&self, first: char) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let k = self.kernel.borrow();
        let mut q = k.db.prepare_cached("SELECT entity FROM fact INDEXED BY typed WHERE prop = 'standard/type' ORDER BY pos").expect("the types");
        let mut rows = q.query([]).expect("the types");
        while let Some(x) = rows.next().expect("a type") {
            let entity: String = x.get(0).unwrap();
            if entity.starts_with(first) && seen.insert(entity.clone()) {
                out.push(entity);
            }
        }
        if fault(63) {
            out.sort(); // in the order of the names, not of their typing
        }
        out
    }

    pub fn typed(&self, limit: usize) -> Vec<Rc<str>> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        {
            let k = self.kernel.borrow();
            // the partial index `typed` (stage 5.4): the property written out, so it is used
            let mut q = k.db.prepare_cached("SELECT entity FROM fact INDEXED BY typed WHERE prop = 'standard/type' ORDER BY pos").expect("the types");
            let mut rows = q.query([]).expect("the types");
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
        if let Some(v) = self.from_cards(entity, prop, t, r, single, limit) {
            return v;
        }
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

    /// Step 6: the facts in force, from the cards of the batch.
    fn from_cards(&self, entity: &Rc<str>, prop: &str, t: i128, r: i128, single: bool, limit: usize) -> Option<Vec<usize>> {
        let a = self.at_cards.borrow();
        let a = a.as_ref()?;
        if !a.entities.contains(entity) {
            return None;
        }
        if a.t != t || a.r != r {
            self.stats.borrow_mut().card_fallback += 1;
            return None;
        }
        let p = self.text(prop);
        match &a.projected {
            Some(handed) if handed.contains(&(p.clone(), !single)) => {}
            Some(_) => {
                a.asked.borrow_mut().insert((p, !single));
                self.stats.borrow_mut().card_fallback += 1;
                return None;
            }
            None => {
                a.asked.borrow_mut().insert((p.clone(), !single));
            }
        }
        self.stats.borrow_mut().card_served += 1;
        // the lists are sorted when the batch is arranged: one value by fact, many by (valid, recorded, fact)
        Some(match a.inforce.get(&(entity.clone(), p, !single)) {
            Some(v) => v.iter().map(|x| x.0).filter(|&p| p < limit).collect(),
            None => vec![],
        })
    }

    pub fn is_redacted(&self, f: usize, r: i128, limit: usize) -> bool {
        if let Some(a) = self.at_cards.borrow().as_ref() {
            if a.r == r && a.raw.contains_key(&f) {
                return a.redacted.contains(&f);
            }
        }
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
        let since = std::time::Instant::now();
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
        crate::agg::spend(crate::agg::APPLY, since);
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
            if cache.len() + written.len() >= self.cache_facts.get() {
                cache.clear();
            }
            for (i, f) in written.into_iter().enumerate() {
                cache.insert(c + i, f);
            }
        }
        self.committed.set(c + n);
        if !fault(57) {
            // the facts are read from storage alone now
            let since = std::time::Instant::now();
            self.keep_cards(&group, c)?;
            self.stats.borrow_mut().cards_ns += since.elapsed().as_nanos() as u64;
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
    /// Groups kept in the transaction still open; committed every `every`
    /// groups or every second (D-142: the cards do not wait for the disk
    /// per group; what a stop loses is kept again from the index).
    open: Cell<usize>,
    since: Cell<std::time::Instant>,
    every: usize,
}

/// One action as the cards need it: its recorded time and the pairs of
/// entity and property its facts touch, in order.
pub struct Step {
    pub recorded: i64,
    pub facts: usize,
    pub pairs: Vec<(Rc<str>, Rc<str>)>,
}

impl Cards {
    /// `actions`: those the index holds, taken as kept by a store of cards
    /// made before the cards knew how far they had come (stage 5.3).
    pub fn open(dir: &std::path::Path, every: usize, actions: usize) -> K<Cards> {
        let config = duckdb::Config::default().threads(1).map_err(e)?.max_memory("1GB").map_err(e)?;
        let db = duckdb::Connection::open_with_flags(dir.join("cards.duckdb"), config).map_err(e)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS card(entity VARCHAR, prop VARCHAR, many BOOLEAN, fact BIGINT,
                vkey BIGINT, rkey BIGINT, valid_from BIGINT, valid_until BIGINT, known_from BIGINT, known_until BIGINT);",
        )
        .map_err(e)?;
        let has: i64 = db
            .query_row("SELECT count(*) FROM information_schema.tables WHERE table_name = 'kept_upto'", [], |r| r.get(0))
            .map_err(e)?;
        if has == 0 {
            let cards: i64 = db.query_row("SELECT count(*) FROM card", [], |r| r.get(0)).map_err(e)?;
            let upto = if cards > 0 { actions as i64 } else { 0 };
            db.execute_batch(&format!("CREATE TABLE kept_upto(actions BIGINT); INSERT INTO kept_upto VALUES ({upto});")).map_err(e)?;
        }
        Ok(Cards { db, open: Cell::new(0), since: Cell::new(std::time::Instant::now()), every })
    }

    /// The actions whose cards are kept.
    pub fn upto(&self) -> K<usize> {
        let n: i64 = self.db.query_row("SELECT actions FROM kept_upto", [], |r| r.get(0)).map_err(e)?;
        Ok(n as usize)
    }

    /// The transaction still open, committed.
    pub fn flush(&self) -> K<()> {
        if self.open.get() > 0 {
            self.db.execute_batch("COMMIT").map_err(e)?;
            self.open.set(0);
        }
        Ok(())
    }
}

impl Live {
    /// The cards of the actions the index holds and the cards do not, kept
    /// again from the index after a stop (D-142), a hundred actions at a time.
    pub fn recover_cards(&self) -> K<usize> {
        let cards = match &self.cards {
            Some(c) => c,
            None => return Ok(0),
        };
        let (from, to) = (cards.upto()?, self.actions());
        if from > to {
            return Err(format!("the cards are kept for {from} actions, the index holds {to}"));
        }
        if fault(60) {
            cards.db.execute("UPDATE kept_upto SET actions = ?", duckdb::params![to as i64]).map_err(e)?;
            return Ok(0);
        }
        // the first fact of action `from`: the facts are in the order of their actions
        let mut start: i64 = if from == 0 {
            0
        } else {
            let k = self.kernel.borrow();
            k.db.query_row(
                "SELECT ifnull((SELECT pos FROM fact WHERE action < ?1 ORDER BY pos DESC LIMIT 1) + 1, 0)",
                params![from as i64],
                |r| r.get(0),
            )
            .map_err(e)?
        };
        let mut a = from;
        while a < to {
            let b = (a + 100).min(to);
            let mut steps: Vec<Step> = Vec::new();
            let first = start as usize;
            {
                let k = self.kernel.borrow();
                let mut q = k.db.prepare_cached("SELECT recorded_us FROM action WHERE pos >= ?1 AND pos < ?2 ORDER BY pos").map_err(e)?;
                let mut rows = q.query(params![a as i64, b as i64]).map_err(e)?;
                while let Some(r) = rows.next().map_err(e)? {
                    steps.push(Step { recorded: r.get(0).map_err(e)?, facts: 0, pairs: vec![] });
                }
                let mut q = k.db.prepare_cached("SELECT pos, action, entity, prop FROM fact WHERE pos >= ?1 ORDER BY pos").map_err(e)?;
                let mut rows = q.query(params![start]).map_err(e)?;
                while let Some(r) = rows.next().map_err(e)? {
                    let action: i64 = r.get(1).map_err(e)?;
                    if action as usize >= b {
                        break;
                    }
                    let (entity, prop): (String, String) = (r.get(2).map_err(e)?, r.get(3).map_err(e)?);
                    let s = &mut steps[action as usize - a];
                    s.facts += 1;
                    start += 1;
                    let pair = (self.name(&entity), self.text(&prop));
                    if !s.pairs.contains(&pair) {
                        s.pairs.push(pair);
                    }
                }
            }
            self.keep_cards_of(&steps, first, b)?;
            a = b;
        }
        cards.flush()?;
        Ok(to - from)
    }

    /// The cards of a group, kept.
    pub fn keep_cards(&self, group: &[Written], first_fact: usize) -> K<()> {
        let steps: Vec<Step> = group
            .iter()
            .map(|w| {
                let mut pairs: Vec<(Rc<str>, Rc<str>)> = Vec::new();
                for f in &w.facts {
                    let k = (f.entity.clone(), self.text(&f.prop));
                    if !pairs.contains(&k) {
                        pairs.push(k);
                    }
                }
                Step { recorded: w.action.recorded.us as i64, facts: w.facts.len(), pairs }
            })
            .collect();
        self.keep_cards_of(&steps, first_fact, self.actions.get())
    }

    /// The cards of actions in order, kept: per action, per property of an
    /// entity it touches, the cards in force before and after it; those
    /// gone are closed at its recorded time (or dropped, if opened at that
    /// same time), those new are opened. `upto`: the actions kept after.
    fn keep_cards_of(&self, group: &[Step], first_fact: usize, upto: usize) -> K<()> {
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
            pos += w.facts;
            let r = w.recorded;
            for (entity, prop) in w.pairs.iter().cloned() {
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
        if cards.open.get() == 0 {
            db.execute_batch("BEGIN").map_err(e)?;
            cards.since.set(std::time::Instant::now());
        }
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
        db.execute("UPDATE kept_upto SET actions = ?", duckdb::params![upto as i64]).map_err(e)?;
        cards.open.set(cards.open.get() + 1);
        if cards.open.get() >= cards.every || cards.since.get().elapsed().as_secs_f64() >= 1.0 {
            cards.flush()?;
        }
        Ok(())
    }
}

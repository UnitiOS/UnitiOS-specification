//! Kept values updated by difference (step 5, stage 5.3; C3, what is kept
//! ready): `count(all(C, c.p = this))` and `sum(all(C, c.p = this), c → …)`
//! of one entity, kept as a timeline over valid time, at the latest
//! knowledge. Each member's share is a step function of valid time, worked
//! out by the evaluator from the member's own facts (eval.rs, `share_of`);
//! the timeline is the sum of the shares. An action that touches a member
//! changes the timeline by the difference of the member's share before and
//! after it. Never used for a past R.
//!
//! Only the timeline is kept, not the shares: a share is worked out again
//! from the member's facts when needed. A timeline an action touched, and
//! that was not asked while the action was checked, is built again when
//! next asked.
//!
//! Kept only while it is plain: every share a number of one unit, or a zero
//! without a unit, read from the member's own facts. Otherwise — a share
//! not computable, of another unit, reading other entities — the value is
//! computed from the facts as in step 4.
//!
//! Criterion 2: set against a calculation from the facts when the judge
//! asks (rung 3, CORE_CHECK_KEPT).

use crate::value::*;
use num_traits::Zero;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

/// A member's share from a valid time on: none (not a member then), or a
/// number and whether it has the unit of the timeline.
pub type Share = Option<(Q, bool)>;

/// A member's shares over valid time: (from, the time as written, share).
pub type Steps = Vec<(i128, Value, Share)>;

#[derive(Default)]
pub struct Timeline {
    /// The unit of the shares, once one has a unit; `None` for none yet.
    pub unit: Option<Unit>,
    /// Whether a share is a number without a unit, not zero.
    pub numbers: bool,
    /// Changes over valid time: the sum, the count of shares with the
    /// unit, the count of members; with the time as written.
    deltas: BTreeMap<i128, (Q, i64, i64, Value)>,
    prefix: Option<Vec<(i128, Q, i64, i64)>>,
    pub plain: bool,
    /// Touched by an action and not asked while it was checked: built again.
    pub stale: bool,
}

fn add_steps(deltas: &mut BTreeMap<i128, (Q, i64, i64, Value)>, steps: &Steps, sign: i64) {
    let mut prev: (Q, i64, i64) = (Q::zero(), 0, 0);
    for (t, v, s) in steps {
        let now = match s {
            Some((q, u)) => (q.clone(), if *u { 1 } else { 0 }, 1),
            None => (Q::zero(), 0, 0),
        };
        let d = (now.0.clone() - prev.0.clone(), now.1 - prev.1, now.2 - prev.2);
        if !(d.0.is_zero() && d.1 == 0 && d.2 == 0) {
            let e = deltas.entry(*t).or_insert_with(|| (Q::zero(), 0, 0, v.clone()));
            e.0 = e.0.clone() + d.0 * Q::from_integer(sign.into());
            e.1 += d.1 * sign;
            e.2 += d.2 * sign;
        }
        prev = now;
    }
}

impl Timeline {
    pub fn new() -> Timeline {
        Timeline { plain: true, ..Default::default() }
    }

    /// A member's shares changed: the old taken away, the new added.
    pub fn change(&mut self, old: &Steps, new: &Steps) {
        add_steps(&mut self.deltas, old, -1);
        add_steps(&mut self.deltas, new, 1);
        self.deltas.retain(|_, d| !(d.0.is_zero() && d.1 == 0 && d.2 == 0));
        self.prefix = None;
    }

    /// The sum, the count of shares with the unit, and the count of members at T.
    pub fn at(&mut self, t: i128) -> (Q, i64, i64) {
        if self.prefix.is_none() {
            let mut p = Vec::with_capacity(self.deltas.len());
            let mut acc: (Q, i64, i64) = (Q::zero(), 0, 0);
            for (k, d) in &self.deltas {
                acc = (acc.0 + d.0.clone(), acc.1 + d.1, acc.2 + d.2);
                p.push((*k, acc.0.clone(), acc.1, acc.2));
            }
            self.prefix = Some(p);
        }
        let p = self.prefix.as_ref().unwrap();
        let i = p.partition_point(|x| x.0 <= t);
        if i == 0 {
            return (Q::zero(), 0, 0);
        }
        let x = &p[i - 1];
        (x.1.clone(), x.2, x.3)
    }

    /// The valid times where the value changes, with the times as written.
    pub fn breakpoints(&self) -> Vec<(i128, Value)> {
        self.deltas.iter().map(|(k, d)| (*k, d.3.clone())).collect()
    }

    pub fn share_at(steps: &Steps, t: i128) -> Share {
        let i = steps.partition_point(|x| x.0 <= t);
        if i == 0 {
            None
        } else {
            steps[i - 1].2.clone()
        }
    }
}

/// A member's shares before and after an action being checked.
pub type Overlay = Vec<(Rc<str>, Steps, Steps)>;

thread_local! {
    /// The time spent on the kept values, in ns (stage 5.4): building a
    /// timeline from all its members, working out an action's difference,
    /// and applying it when the action is accepted.
    static SPENT: std::cell::Cell<[u64; 3]> = const { std::cell::Cell::new([0; 3]) };
}

pub const BUILD: usize = 0;
pub const DIFFERENCE: usize = 1;
pub const APPLY: usize = 2;

pub fn spend(what: usize, since: std::time::Instant) {
    let ns = since.elapsed().as_nanos() as u64;
    SPENT.with(|s| {
        let mut x = s.get();
        x[what] += ns;
        s.set(x);
    });
}

pub fn spent() -> [u64; 3] {
    SPENT.with(|s| s.get())
}

/// The kept timelines of a store that runs on, per place in a formula and
/// entity.
#[derive(Default)]
pub struct Aggs {
    pub map: RefCell<HashMap<(usize, Rc<str>), Timeline>>,
    /// Per place: the property and concept, to find a timeline's members.
    pub sites: RefCell<HashMap<usize, (String, String)>>,
    /// Shares worked out for a view after an action, not yet accepted:
    /// (place, entity, limit) -> the members it touches.
    pub overlay: RefCell<HashMap<(usize, Rc<str>, usize), Overlay>>,
    /// At most this many timelines kept, 0 for no limit (stage 5.5: the heavy
    /// report in a tenth of the memory); past it, all are dropped and each is
    /// built again from the facts when next asked.
    pub limit: std::cell::Cell<usize>,
}

impl Aggs {
    /// An accepted action: the timelines asked while it was checked change
    /// by its members' differences; the others it touched are built again
    /// when next asked. `touched`: the timelines the action touches.
    pub fn accept(&self, touched: &[(usize, Rc<str>)], limit: usize) {
        let overlay = std::mem::take(&mut *self.overlay.borrow_mut());
        let mut map = self.map.borrow_mut();
        for (s, x) in touched {
            let tl = match map.get_mut(&(*s, x.clone())) {
                Some(t) => t,
                None => continue,
            };
            match overlay.get(&(*s, x.clone(), limit)) {
                Some(o) if !tl.stale => {
                    for (i, (_, old, new)) in o.iter().enumerate() {
                        if fault(50) && i == 0 {
                            continue; // the first member's difference lost
                        }
                        tl.change(old, new);
                    }
                }
                _ => tl.stale = true,
            }
        }
    }

    /// Where a kept timeline changes, as a view of `limit` facts sees it.
    pub fn breakpoints(&self, site: usize, x: &Rc<str>, limit: usize) -> Vec<(i128, Value)> {
        let mut out: Vec<(i128, Value)> = self.map.borrow().get(&(site, x.clone())).map(|t| t.breakpoints()).unwrap_or_default();
        if let Some(o) = self.overlay.borrow().get(&(site, x.clone(), limit)) {
            for (_, old, new) in o {
                for (k, v, _) in old.iter().chain(new.iter()) {
                    out.push((*k, v.clone()));
                }
            }
        }
        out
    }
}

//! The write gate, in memory (stage 4.2): an action accepted or rejected,
//! ported from the reference calculator's `constraints.py` — the rules of
//! the form of a fact (01 §3), the form rules (04 §2.7), and the constraints
//! (06 §2.12) — with the system's parts of the action (format.md, "Reading
//! the action").

use crate::eval::*;
use crate::json::{obj, J};
use crate::link::{At, Want};
use crate::model::Kind;
use crate::ops::{equals, instant_of};
use crate::store::*;
use crate::value::*;
use std::collections::HashSet;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Rejection {
    pub by: String,
    pub entity: Rc<str>,
    pub at: Value,
    pub reason: Option<String>,
}

pub fn neutral_rejections(r: &[Rejection]) -> J {
    let mut items: Vec<J> = r
        .iter()
        .map(|p| {
            obj(vec![
                ("by", J::s(&p.by)),
                ("entity", J::s(&p.entity)),
                ("at", crate::examples::neutral(&p.at)),
                ("reason", p.reason.as_deref().map(J::s).unwrap_or(J::Null)),
            ])
        })
        .collect();
    items.sort_by_key(crate::json::canonical);
    J::Arr(items)
}

/// Whether the formula reads the action: `before_action(…)` or `this_action`.
pub fn reads_action(x: &J) -> bool {
    match x {
        J::Obj(pairs) => {
            let op = x.get("op").and_then(|o| o.as_str());
            if op == Some("this_action") || (op == Some("call") && x.get("name").and_then(|n| n.as_str()) == Some("before_action")) {
                return true;
            }
            if op == Some("value") {
                return false;
            }
            pairs.iter().any(|(_, v)| reads_action(v))
        }
        J::Arr(a) => a.iter().any(reads_action),
        _ => false,
    }
}

fn unique_times(items: Vec<(Rc<str>, Value)>) -> Vec<(Rc<str>, Value)> {
    let mut out: Vec<(Rc<str>, Value)> = Vec::new();
    for (e, t) in items {
        if !out.iter().any(|(f, u)| *f == e && py_eq(u, &t)) {
            out.push((e, t));
        }
    }
    out
}

fn unique(items: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for t in items {
        if !out.iter().any(|u| py_eq(u, &t)) {
            out.push(t);
        }
    }
    out
}

pub struct Checker<'a> {
    set: &'a Set<'a>,
    before: &'a Store,
    after: &'a Store,
    n_before: usize,
    action: &'a Action,
    ev_before: &'a Ev<'a>,
    ev: &'a Ev<'a>,
}

/// Checks an action: all its rejections; accepted if there are none. The
/// facts of `after` from `n_before` on are the facts of the action.
pub fn check<'a>(set: &'a Set<'a>, before: &'a Store, after: &'a Store, n_before: usize, action: &'a Action, parts: ActionParts) -> R<Vec<Rejection>> {
    if after.facts.len() == n_before {
        return Err(Fail::Notation("action without facts".into()));
    }
    // the kept values follow the recorded facts up to this action
    let set_key: String = set.installed.iter().map(|&m| set.pool.modules[m].full_name()).collect::<Vec<_>>().join(" ");
    crate::kept::follow(&set_key, before);
    let touched = (n_before..after.facts.len()).flat_map(|i| crate::kept::touched_by(&after.facts[i].entity, &after.facts[i].prop)).collect();
    let mut ev_before = Ev::new(set, before, action.recorded);
    ev_before.action = Some(parts.clone());
    ev_before.kept = Some(crate::kept::Use { set: set_key.clone(), after: None });
    let mut ev = Ev::new(set, after, action.recorded);
    ev.action = Some(parts);
    ev.kept = Some(crate::kept::Use { set: set_key, after: Some(touched) });
    ev.before = Some(&ev_before);
    let c = Checker { set, before, after, n_before, action, ev_before: &ev_before, ev: &ev };
    let fact_rules = c.fact_rules()?;
    if !fact_rules.is_empty() {
        return Ok(fact_rules);
    }
    let mut out = c.form_rules()?;
    out.extend(c.constraints()?);
    Ok(out)
}

impl<'a> Checker<'a> {
    fn instant(&self, t: &Value) -> i128 {
        instant_of(t, self.after.zone).us
    }

    fn action_facts(&self) -> std::ops::Range<usize> {
        self.n_before..self.after.facts.len()
    }

    /// The property card at an address, among the installed modules.
    fn card(&self, address: &str) -> Option<At> {
        let (module, name) = address.rsplit_once('/')?;
        for &m in &self.set.installed {
            let md = &self.set.pool.modules[m];
            if md.address == module {
                if let Some(&i) = md.index.get(name) {
                    if md.content[i].kind == Kind::Property {
                        return Some(At { m, i });
                    }
                }
            }
        }
        None
    }

    fn many(&self, card: At) -> bool {
        self.set.pool.item(card).value_type.as_ref().map(|v| v.many).unwrap_or(false)
    }

    // --- The form of a fact (01 §3) -------------------------------------------------

    fn fact_rules(&self) -> R<Vec<Rejection>> {
        let mut rejected = Vec::new();
        let facts = &self.after.facts;
        let reject = |rule: &str, f: &Fact, out: &mut Vec<Rejection>| {
            out.push(Rejection { by: rule.into(), entity: f.entity.clone(), at: f.valid.clone(), reason: None });
        };
        for i in self.action_facts() {
            let f = &facts[i];
            if !f.value.is_empty() != is_value_kind(&f.kind) {
                reject("FACT-2", f, &mut rejected);
            }
            if f.kind != "statement" {
                let t = match f.target {
                    Some(t) if facts[t].entity == f.entity && facts[t].prop == f.prop && t < self.n_before => &facts[t],
                    _ => {
                        reject("FACT-9", f, &mut rejected);
                        continue;
                    }
                };
                if matches!(f.kind.as_str(), "replacement" | "ending") && self.instant(&f.valid) <= self.instant(&t.valid) {
                    reject("FACT-10", f, &mut rejected);
                }
                if f.kind == "correction" && !is_value_kind(&t.kind) {
                    reject("FACT-11", f, &mut rejected);
                }
                if f.kind == "retraction" && t.kind == "retraction" {
                    reject("FACT-13", f, &mut rejected);
                }
            }
            let card = match self.card(&f.prop) {
                Some(c) if f.prop != TYPE_PROPERTY && !self.many(c) => c,
                _ => continue,
            };
            let _ = card;
            let in_force = self.before.valid_facts(&f.entity, &f.prop, &f.valid, self.action.recorded, true);
            if f.kind == "statement" && !in_force.is_empty() && !fault(13) {
                reject("FACT-14", f, &mut rejected);
            }
            if f.kind == "replacement" && !in_force.iter().any(|&g| Some(g) == f.target) {
                reject("FACT-14", f, &mut rejected);
            }
        }
        let mut seen: Vec<(Rc<str>, String, i128)> = Vec::new();
        for i in self.action_facts() {
            let f = &facts[i];
            if !is_value_kind(&f.kind) || f.prop == TYPE_PROPERTY {
                continue;
            }
            match self.card(&f.prop) {
                Some(c) if !self.many(c) => {}
                _ => continue,
            }
            let key = (f.entity.clone(), f.prop.clone(), self.instant(&f.valid));
            if seen.contains(&key) {
                reject("FACT-14", f, &mut rejected);
            }
            seen.push(key);
        }
        Ok(rejected)
    }

    // --- The form rules (04 §2.7) -------------------------------------------------------

    fn types(&self, ev: &Ev, entity: &Rc<str>, t: &Value) -> Vec<String> {
        ev.type_facts(entity, t)
            .into_iter()
            .map(|f| match &ev.store.facts[f].value {
                Value::Concept(c) => c.to_string(),
                _ => String::new(),
            })
            .collect()
    }

    fn ancestors_of(&self, types: &[String]) -> R<Vec<String>> {
        let mut result: Vec<String> = Vec::new();
        for j in types {
            for k in self.set.pool.ancestors(j, &self.set.installed).map_err(Fail::Notation)? {
                if !result.contains(&k) {
                    result.push(k);
                }
            }
        }
        Ok(result)
    }

    /// The properties that apply to those concepts, and whether required.
    fn applies_to_for(&self, concepts: &[String]) -> R<Vec<(String, bool)>> {
        let mut result: Vec<(String, bool)> = Vec::new();
        for &m in &self.set.installed {
            for b in &self.set.pool.modules[m].applies_to {
                let c = self.set.find(m, &b.concept, Want::Concept)?;
                if !concepts.contains(&self.set.pool.address(c)) {
                    continue;
                }
                for (name, required) in &b.properties {
                    let p = self.set.find(m, name, Want::Any)?;
                    if self.set.pool.item(p).kind != Kind::Property {
                        return Err(Fail::Notation(format!("{name} is not property")));
                    }
                    let address = self.set.pool.address(p);
                    match result.iter_mut().find(|(a, _)| *a == address) {
                        Some(x) => x.1 = x.1 || *required,
                        None => result.push((address, *required)),
                    }
                }
            }
        }
        Ok(result)
    }

    fn touched(&self) -> Vec<(Rc<str>, Value)> {
        let facts = &self.after.facts;
        let mut out = Vec::new();
        for i in self.action_facts() {
            let f = &facts[i];
            out.push((f.entity.clone(), f.valid.clone()));
            if matches!(f.kind.as_str(), "correction" | "retraction" | "redaction") {
                if let Some(t) = f.target {
                    out.push((f.entity.clone(), facts[t].valid.clone()));
                }
            }
        }
        out
    }

    fn form_rules(&self) -> R<Vec<Rejection>> {
        let mut rejected = Vec::new();
        let facts = &self.after.facts;
        for i in self.action_facts() {
            let f = &facts[i];
            if f.prop == TYPE_PROPERTY || !is_value_kind(&f.kind) {
                continue;
            }
            let applies = self.applies_to_for(&self.ancestors_of(&self.types(self.ev, &f.entity, &f.valid))?)?;
            if !applies.iter().any(|(a, _)| *a == f.prop) {
                rejected.push(Rejection { by: "CONCEPT-6".into(), entity: f.entity.clone(), at: f.valid.clone(), reason: None });
            }
            if let Some(card) = self.card(&f.prop) {
                let vt = self.set.pool.item(card).value_type.clone().unwrap();
                if vt.type_name == "reference" && !f.value.is_empty() {
                    let d = self.set.find(card.m, vt.to.as_deref().unwrap_or(""), Want::Concept)?;
                    let e = match &f.value {
                        Value::Entity(e) => Some(e.clone()),
                        _ => None,
                    };
                    if !self.ev.is_a(e.as_ref(), &self.set.pool.address(d), &f.valid)? && !fault(14) {
                        rejected.push(Rejection { by: "VALUE-16".into(), entity: f.entity.clone(), at: f.valid.clone(), reason: None });
                    }
                }
            }
        }
        for (entity, t) in unique_times(self.touched()) {
            let required = self.applies_to_for(&self.ancestors_of(&self.types(self.ev, &entity, &t))?)?;
            let required_before = self.applies_to_for(&self.ancestors_of(&self.types(self.ev_before, &entity, &t))?)?;
            for (address, w) in &required {
                let single = self.card(address).map(|c| !self.many(c)).unwrap_or(false);
                if *w && self.after.valid_facts(&entity, address, &t, self.action.recorded, single).is_empty() {
                    let was_required = required_before.iter().any(|(a, r)| a == address && *r);
                    if was_required && self.before.valid_facts(&entity, address, &t, self.action.recorded, single).is_empty() {
                        continue;
                    }
                    rejected.push(Rejection { by: "CONCEPT-18".into(), entity: entity.clone(), at: t.clone(), reason: None });
                    break;
                }
            }
        }
        Ok(rejected)
    }

    // --- The constraints (06 §2.12) ---------------------------------------------------------

    fn constraints(&self) -> R<Vec<Rejection>> {
        let mut rejected = Vec::new();
        let action_times = unique(self.touched().into_iter().map(|(_, t)| t).collect());
        let mut start = &action_times[0];
        for t in &action_times {
            if self.instant(t) < self.instant(start) {
                start = t;
            }
        }
        let touched: HashSet<Rc<str>> = self.action_facts().map(|i| self.after.facts[i].entity.clone()).collect();
        let mut other_times = action_times.clone();
        for f in &self.after.facts {
            if f.recorded.us <= self.action.recorded.us && self.instant(&f.valid) > self.instant(start) {
                other_times.push(f.valid.clone());
            }
        }
        let mut other_times = unique(other_times);
        other_times.sort_by_key(|t| self.instant(t));
        let mut sorted_action_times = action_times.clone();
        sorted_action_times.sort_by_key(|t| self.instant(t));
        for &m in &self.set.installed {
            for (i, it) in self.set.pool.modules[m].content.iter().enumerate() {
                if it.kind != Kind::Rule("constraint".into()) {
                    continue;
                }
                let s = At { m, i };
                let concept = self.set.pool.address(self.set.find(m, it.concept.as_deref().unwrap_or(""), Want::Concept)?);
                if reads_action(it.formula.as_ref().unwrap()) {
                    for t in &sorted_action_times {
                        rejected.extend(self.constraint_at(s, &concept, t, Some(&touched))?);
                    }
                } else {
                    for t in &other_times {
                        rejected.extend(self.constraint_at(s, &concept, t, None)?);
                    }
                }
            }
        }
        Ok(rejected)
    }

    fn constraint_at(&self, s: At, concept: &str, t: &Value, only: Option<&HashSet<Rc<str>>>) -> R<Vec<Rejection>> {
        let mut rejected = Vec::new();
        let existed_before: HashSet<Rc<str>> = self.ev_before.entities_of(concept, t)?.into_iter().collect();
        for h in self.ev.entities_of(concept, t)? {
            if let Some(o) = only {
                if !o.contains(&h) {
                    continue;
                }
            }
            if existed_before.contains(&h) && only.is_none() {
                // the value of the state before is kept ready for what judges
                // (C3, what is kept ready): computed or taken from the kept
                // values; the evaluation after then uses it where the action
                // touches nothing it read. A pure calculation: its result is
                // used below only as before.
                let _ = Self::evaluate(self.ev_before, s, &h, t);
            }
            let (after, reason) = Self::evaluate(self.ev, s, &h, t)?;
            if after {
                continue;
            }
            if existed_before.contains(&h) && only.is_none() && !Self::evaluate(self.ev_before, s, &h, t)?.0 && !fault(15) {
                continue;
            }
            rejected.push(Rejection { by: self.set.pool.address(s), entity: h, at: t.clone(), reason });
        }
        Ok(rejected)
    }

    /// A constraint that is not computable is not satisfied (CALC-39).
    fn evaluate(ev: &Ev, s: At, h: &Rc<str>, t: &Value) -> R<(bool, Option<String>)> {
        match ev.compute(s, Some(h.clone()), vec![], t) {
            Ok(Value::Bool(b)) => Ok((b, None)),
            Ok(_) => Ok((false, None)),
            Err(Fail::NC(k, _)) => Ok((false, Some(k))),
            Err(e) => Err(e),
        }
    }
}

/// Whether the rejections are the result written (examples.py
/// `_compare_action`, PROOF-32).
pub fn action_as_expected(run: &mut crate::examples::Run, rejections: &[Rejection], result: &J) -> R<bool> {
    if result.has("accepted") {
        return Ok(rejections.is_empty());
    }
    let written = crate::examples::s(result, "rejected_by").ok_or_else(|| Fail::Notation("write accepted, or rejected by …".into()))?;
    let by = if is_rule_id(written) {
        written.to_string()
    } else {
        let c = run.set.find(run.module, written, Want::Rule)?;
        if run.set.pool.item(c).kind != Kind::Rule("constraint".into()) {
            return Err(Fail::Notation(format!("{written} is not a constraint")));
        }
        run.set.pool.address(c)
    };
    let entity = match crate::examples::s(result, "entity") {
        Some(e) => Some(run.entity_named(e)?),
        None => None,
    };
    let at = match crate::examples::s(result, "at") {
        Some(a) => Some(parse_time(a)?),
        None => None,
    };
    if rejections.is_empty() || !rejections.iter().all(|p| p.by == by) {
        return Ok(false);
    }
    for p in rejections {
        let e_ok = entity.as_ref().map(|e| *e == p.entity).unwrap_or(true);
        let a_ok = match &at {
            Some(a) => equals(&p.at, a, run.zone)?,
            None => true,
        };
        if e_ok && a_ok {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_rule_id(s: &str) -> bool {
    match s.split_once('-') {
        Some((a, b)) => !a.is_empty() && a.chars().all(|c| c.is_ascii_uppercase()) && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()),
        None => false,
    }
}

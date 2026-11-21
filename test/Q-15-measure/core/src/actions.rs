//! The examples of an action (accept, reject) and of a call of a kind of
//! action (stage 4.2). An action is run as the reference calculator's
//! `examples.py` runs it; a call is turned into facts by the rule of
//! format.md, "From a call to facts", ported from the stand-in `expand` of
//! `system_forms.py` — with "in force" read from the facts by the standard's
//! steps (`form/01` §2.5), at the call's valid time, as known when it is
//! recorded — and the action it becomes is checked by the write gate.

use crate::eval::*;
use crate::examples::*;
use crate::gate::*;
use crate::json::{canonical, obj, J};
use crate::link::Want;
use crate::model::Kind;
use crate::store::*;
use crate::value::*;
use std::collections::HashMap;
use std::rc::Rc;

fn arr(x: Option<&J>) -> &[J] {
    x.and_then(|v| v.as_arr()).map(|a| a.as_slice()).unwrap_or(&[])
}

fn pairs(x: Option<&J>) -> &[(String, J)] {
    x.and_then(|v| v.as_obj()).map(|a| a.as_slice()).unwrap_or(&[])
}

fn get<'j>(x: &'j [(String, J)], k: &str) -> Option<&'j J> {
    x.iter().find(|(n, _)| n == k).map(|(_, v)| v)
}

/// The parts of the action, the system's included.
pub fn parts(run: &mut Run, a: &J, actor: Rc<str>, approver: Option<Rc<str>>) -> R<ActionParts> {
    let kind = match s(a, "action_kind") {
        Some(k) => Value::Choice(Rc::from(format!("kind of action: {k}"))),
        None => Value::Empty,
    };
    let task = match s(a, "task") {
        Some(t) => Value::Entity(run.entity_named(t)?),
        None => Value::Empty,
    };
    let on_behalf_of = match s(a, "on_behalf_of") {
        Some(t) => Value::Entity(run.entity_named(t)?),
        None => Value::Empty,
    };
    Ok(ActionParts {
        actor: Value::Entity(actor),
        approver: approver.map(Value::Entity).unwrap_or(Value::Empty),
        kind,
        task,
        on_behalf_of,
    })
}

pub fn actor_of(run: &mut Run, a: &J) -> R<(Rc<str>, Option<Rc<str>>)> {
    let actor = match s(a, "actor") {
        Some(x) => run.entity_named(x)?,
        None => example_actor(),
    };
    let approver = match s(a, "approver") {
        Some(x) => Some(run.entity_named(x)?),
        None => None,
    };
    Ok((actor, approver))
}

/// The questions asked after an action that was accepted.
fn ask_all<'a>(set: &'a Set<'a>, run: &Run<'a>, store: &Store, questions: &'a [J]) -> R<Vec<J>> {
    let mut answers = Vec::new();
    for qn in questions {
        let r_time = run.to_instant(s(qn, "R").unwrap_or(""))?;
        let ev = Ev::new(set, store, r_time);
        let result = run.ask(&ev, qn);
        if let Err(e) = &result {
            if !matches!(e, Fail::NC(..)) {
                return Err(e.clone());
            }
        }
        let ok = match qn.get("result") {
            Some(x) => as_expected(run, &result, x)?,
            None => false,
        };
        answers.push(neutral_result(&result).with("as_expected", J::Bool(ok)));
    }
    Ok(answers)
}

fn finish(name: &str, status: R<&'static str>, mut parts: Vec<(&str, J)>) -> J {
    let status = match status {
        Ok(s) => s,
        Err(e) => {
            if std::env::var("CORE_DEBUG").is_ok() {
                eprintln!("{name}: {e:?}");
            }
            status_of(&e)
        }
    };
    parts.push(("example", J::s(name)));
    parts.push(("status", J::s(status)));
    obj(parts)
}

/// An example of the kind accept or reject.
pub fn run_action<'a>(set: &'a Set<'a>, module: usize, name: &str, card: &'a J) -> J {
    let mut rejections = J::Arr(vec![]);
    let mut action_ok = false;
    let mut answers = Vec::new();
    let status = (|| -> R<&'static str> {
        for k in ["kind", "title", "explanation"] {
            if !card.has(k) {
                return Err(Fail::Notation(format!("example without {k} (PROOF-2)")));
            }
        }
        if s(card, "status") == Some("replaced") {
            return Ok("replaced");
        }
        let mut run = Run::new(set, module, card)?;
        run.load_facts(name, card)?;
        let questions: &'a [J] = arr(card.get("questions"));
        if s(card, "kind") == Some("reject") && !questions.is_empty() {
            return Err(Fail::Notation("a reject example holds one action and one result".into()));
        }
        let a = card.get("action").ok_or_else(|| Fail::Notation("an example of an action has its action".into()))?;
        let recorded = run.to_instant(s(a, "recorded").ok_or_else(|| Fail::Notation("an action MUST name its recorded time".into()))?)?;
        let (actor, approver) = actor_of(&mut run, a)?;
        run.actions.push(Action { recorded, actor: actor.clone(), approver: approver.clone() });
        let index = run.actions.len() - 1;
        let n_before = run.facts.len();
        for row in arr(a.get("facts")) {
            let f = run.fact(row, None, Some(index))?;
            run.facts.push(f);
            run.written.push(row.get("value").cloned());
        }
        let p = parts(&mut run, a, actor, approver)?;
        let before = Store::new(run.facts[..n_before].to_vec(), run.actions.clone(), run.zone);
        let after = Store::new(run.facts.clone(), run.actions.clone(), run.zone);
        let action = run.actions[index].clone();
        let r = check(set, &before, &after, n_before, &action, p)?;
        rejections = neutral_rejections(&r);
        action_ok = action_as_expected(&mut run, &r, a.get("result").unwrap_or(&J::Null))?;
        if action_ok {
            answers = ask_all(set, &run, &after, questions)?;
        }
        Ok("ran")
    })();
    finish(name, status, vec![("rejections", rejections), ("action_as_expected", J::Bool(action_ok)), ("answers", J::Arr(answers))])
}

// --- A call of a kind of action ---------------------------------------------------------

/// A fact a call records, before it is read as a fact.
pub struct Stored {
    pub entity: String,
    pub property: String,
    pub value: Option<J>,
    pub kind: Option<&'static str>,
    pub target: Option<usize>,
    pub valid: Value,
}

struct Expansion<'r, 'a> {
    run: &'r mut Run<'a>,
    /// The facts "in force" is read from: those of the run (the examples),
    /// or the store that runs on (step 5).
    on: Option<&'r Store>,
    call: &'a J,
    t: Value,
    recorded: Instant,
    stored: Vec<Stored>,
    wrong: Vec<String>,
}

impl<'r, 'a> Expansion<'r, 'a> {
    fn property(&self, name: &str) -> R<(String, bool)> {
        let p = self.run.set.find(self.run.module, name, Want::Any)?;
        let item = self.run.set.pool.item(p);
        if item.kind != Kind::Property {
            return Err(Fail::Notation(format!("{name} is not a property")));
        }
        Ok((self.run.set.pool.address(p), item.value_type.as_ref().map(|v| v.many).unwrap_or(false)))
    }

    /// "In force" at the call's valid time, as known when it is recorded.
    fn in_force(&mut self, entity: &str, property: &str) -> R<Vec<usize>> {
        let (address, many) = self.property(property)?;
        let e = self.run.entity_named(entity)?;
        let own;
        let store = match self.on {
            Some(s) => s,
            None => {
                own = Store::new(self.run.facts.clone(), self.run.actions.clone(), self.run.zone);
                &own
            }
        };
        let mut facts = store.valid_facts(&e, &address, &self.t, self.recorded, !many);
        if fault(16) {
            let end = Value::Instant(Instant { us: i128::MAX / 2, off: 0 });
            facts = store.valid_facts(&e, &address, &end, self.recorded, !many);
        }
        Ok(facts)
    }

    fn same(&mut self, f: usize, v: &J, property: &str) -> R<bool> {
        let p = self.run.set.find(self.run.module, property, Want::Any)?;
        let x = self.run.parse_value(v, p)?;
        Ok(match self.on {
            Some(s) => py_eq(&s.fact(f).value, &x),
            None => py_eq(&self.run.facts[f].value, &x),
        })
    }

    fn store(&mut self, entity: &str, property: &str, value: Option<J>, kind: Option<&'static str>, target: Option<usize>) {
        let valid = match (kind, target) {
            (Some("correction" | "retraction"), Some(t)) if !fault(17) => match self.on {
                Some(s) => s.fact(t).valid.clone(),
                None => self.run.facts[t].valid.clone(),
            },
            _ => self.t.clone(),
        };
        self.stored.push(Stored { entity: entity.into(), property: property.into(), value, kind, target, valid });
    }

    /// One part or fixed fact, by its mode and the number of values of its
    /// property (format.md, "From a call to facts").
    fn record(&mut self, entity: &str, property: &str, value: Option<&J>, mode: Option<&str>, what: &str) -> R<()> {
        let listed = matches!(value, Some(J::Arr(_)));
        let current = self.in_force(entity, property)?;
        let (_, many) = self.property(property)?;
        if !many {
            if listed {
                self.wrong.push(format!("{what}: a list, for a property with one value"));
                return Ok(());
            }
            match mode {
                None => match value {
                    None => self.wrong.push(format!("{what}: no value")),
                    Some(v) => match current.first() {
                        Some(&c) if !fault(18) => self.store(entity, property, Some(v.clone()), Some("replacement"), Some(c)),
                        Some(_) => self.store(entity, property, Some(v.clone()), None, None),
                        None => self.store(entity, property, Some(v.clone()), None, None),
                    },
                },
                Some("add") => self.wrong.push(format!("{what}: a value is added only to a property with many values")),
                Some(m) if current.is_empty() => self.wrong.push(format!("{what}: no value in force to {m}")),
                Some("correct") => match value {
                    None => self.wrong.push(format!("{what}: no value")),
                    Some(v) => self.store(entity, property, Some(v.clone()), Some("correction"), Some(current[0])),
                },
                Some(m) => {
                    if value.is_some() {
                        self.wrong.push(format!("{what}: to {m} the value of a property with one value, no value is given"));
                    } else {
                        let k = if m == "end" { "ending" } else { "retraction" };
                        self.store(entity, property, None, Some(k), Some(current[0]));
                    }
                }
            }
            return Ok(());
        }
        let values: Vec<J> = match value {
            Some(J::Arr(a)) => a.clone(),
            Some(v) => vec![v.clone()],
            None => vec![J::Null],
        };
        match mode {
            None => {
                if !listed {
                    self.wrong.push(format!("{what}: to set a property with many values, a list is given"));
                    return Ok(());
                }
                for &f in &current {
                    let mut kept = false;
                    for v in &values {
                        kept |= self.same(f, v, property)?;
                    }
                    if !kept {
                        self.store(entity, property, None, Some("ending"), Some(f));
                    }
                }
                for v in &values {
                    let mut there = false;
                    for &f in &current {
                        there |= self.same(f, v, property)?;
                    }
                    if !there {
                        self.store(entity, property, Some(v.clone()), None, None);
                    }
                }
            }
            Some("add") => {
                if value.is_none() {
                    self.wrong.push(format!("{what}: no value"));
                    return Ok(());
                }
                for v in &values {
                    self.store(entity, property, Some(v.clone()), None, None);
                }
            }
            Some("correct") => self.wrong.push(format!("{what}: a value of many is not corrected; it is retracted, and the right one added")),
            Some(m) => {
                let k = if m == "end" { "ending" } else { "retraction" };
                let mut targets = Vec::new();
                let mut missing = false;
                if value.is_none() {
                    targets = current.clone();
                } else {
                    for v in &values {
                        let mut found = false;
                        for &f in &current {
                            if self.same(f, v, property)? {
                                targets.push(f);
                                found = true;
                            }
                        }
                        missing |= !found;
                    }
                }
                if targets.is_empty() || missing {
                    self.wrong.push(format!("{what}: no such value in force to {m}"));
                    return Ok(());
                }
                for f in targets {
                    self.store(entity, property, None, Some(k), Some(f));
                }
            }
        }
        Ok(())
    }
}

fn is_true(x: Option<&J>) -> bool {
    x.map(|v| v.is_true()).unwrap_or(false)
}

/// The facts a call records — as the example states them — and what is
/// wrong with the call.
pub fn expand<'a>(run: &mut Run<'a>, kind: &'a J, call: &'a J) -> R<(Vec<J>, Vec<Stored>, Vec<String>)> {
    expand_on(run, kind, call, None)
}

/// The facts a call records, "in force" read from `on` when given (step 5:
/// the store that runs on; no rows are written out for it).
pub fn expand_on<'r, 'a>(run: &'r mut Run<'a>, kind: &'a J, call: &'a J, on: Option<&'r Store>) -> R<(Vec<J>, Vec<Stored>, Vec<String>)> {
    let declared = pairs(kind.get("entities"));
    let given = pairs(kind.get("given"));
    let called = pairs(call.get("entities"));
    let t_text = match s(call, "valid") {
        Some(t) => t,
        None => return Ok((vec![], vec![], vec!["the call has no valid time".into()])),
    };
    if is_true(kind.get("as_written")) {
        return Ok((vec![], vec![], vec!["the facts of this kind are given as written".into()]));
    }
    let recorded = run.to_instant(s(call, "recorded").unwrap_or(""))?;
    let mut x = Expansion { run, on, call, t: parse_time(t_text)?, recorded, stored: vec![], wrong: vec![] };
    if is_true(kind.get("reason_required")) && !call.has("reason") {
        x.wrong.push("a reason is required".into());
    }
    for (name, _) in called {
        if get(declared, name).is_none() {
            x.wrong.push(format!("entity {name:?} is not of this kind of action"));
        }
    }
    let instances: Vec<(&str, &[J])> = declared.iter().map(|(n, _)| (n.as_str(), arr(get(called, n)))).collect();
    let inst = |n: &str| instances.iter().find(|(m, _)| *m == n).map(|(_, v)| *v).unwrap_or(&[]);
    let mut role_of: HashMap<String, String> = HashMap::new();
    let mut parent: HashMap<String, Option<String>> = HashMap::new();
    for (name, d) in declared {
        if !is_true(d.get("repeats")) && inst(name).len() != 1 {
            x.wrong.push(format!("entity {name:?} is given {} times, not once", inst(name).len()));
        }
        for one in inst(name) {
            let id = s(one, "id").unwrap_or("").to_string();
            if role_of.contains_key(&id) {
                x.wrong.push(format!("id {id:?} is used twice"));
            }
            role_of.insert(id, name.clone());
        }
    }
    for (name, d) in declared {
        let outer = s(d, "within");
        for one in inst(name) {
            let id = s(one, "id").unwrap_or("").to_string();
            parent.insert(id.clone(), None);
            match outer {
                Some(o) if get(declared, o).is_some() => {
                    if is_true(get(declared, o).unwrap().get("repeats")) {
                        match s(one, "within") {
                            Some(w) if role_of.get(w).map(|r| r == o).unwrap_or(false) => {
                                parent.insert(id, Some(w.to_string()));
                            }
                            _ => x.wrong.push(format!("{id:?} does not say which {o} it is within")),
                        }
                    } else if one.has("within") {
                        x.wrong.push(format!("{id:?} names what it is within, and there is only one {o}"));
                    } else if inst(o).len() == 1 {
                        parent.insert(id, s(&inst(o)[0], "id").map(|v| v.to_string()));
                    }
                }
                _ => {
                    if one.has("within") {
                        x.wrong.push(format!("{id:?} names what it is within, and its kind names none"));
                    }
                }
            }
        }
    }
    let ancestors = |i: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut i = i.to_string();
        while let Some(Some(p)) = parent.get(&i) {
            out.push(p.clone());
            i = p.clone();
        }
        out
    };
    let related = |i: &str, other: &str| -> Vec<String> {
        let above: Vec<String> = ancestors(i).into_iter().filter(|a| role_of.get(a).map(|r| r == other).unwrap_or(false)).collect();
        if !above.is_empty() {
            return above;
        }
        let below: Vec<String> = inst(other)
            .iter()
            .map(|one| s(one, "id").unwrap_or("").to_string())
            .filter(|id| ancestors(id).iter().any(|a| a == i))
            .collect();
        if !below.is_empty() || get(declared, other).map(|d| is_true(d.get("repeats"))).unwrap_or(false) {
            return below;
        }
        inst(other).iter().map(|one| s(one, "id").unwrap_or("").to_string()).collect()
    };
    let fixed = pairs(kind.get("fixed"));
    for (name, d) in declared {
        for one in inst(name) {
            let i = s(one, "id").unwrap_or("").to_string();
            let is_new = s(d, "is") == Some("new") || is_true(one.get("new"));
            if one.has("new") && s(d, "is") != Some("existing_or_new") {
                x.wrong.push(format!("{i:?} says it is new; only an entity that may be found or created says so"));
            }
            if let Some(c) = s(one, "concept") {
                if !(is_new && is_true(d.get("narrower"))) {
                    x.wrong.push(format!("{i:?} names its concept; only a new entity whose kind allows a narrower one does"));
                } else {
                    let below = match (x.run.set.find(x.run.module, c, Want::Concept), x.run.set.find(x.run.module, s(d, "concept").unwrap_or(""), Want::Concept)) {
                        (Ok(a), Ok(b)) => x.run.set.is_a(&x.run.set.pool.address(a), &x.run.set.pool.address(b))?,
                        _ => false,
                    };
                    if !below {
                        x.wrong.push(format!("{i:?}: {c:?} is not known to be below its kind's concept"));
                    }
                }
            }
            if is_new {
                if !d.has("concept") {
                    x.wrong.push(format!("{i:?} is new and its kind names no concept"));
                }
                let c = s(one, "concept").or_else(|| s(d, "concept")).unwrap_or("");
                x.store(&i, "type", Some(obj(vec![("concept", J::s(c))])), None, None);
            }
            for (part, value) in pairs(one.get("given")) {
                let g = match get(given, part) {
                    Some(g) if s(g, "entity") == Some(name.as_str()) => g,
                    _ => {
                        x.wrong.push(format!("part {part:?} is not a part of {name:?}"));
                        continue;
                    }
                };
                let mut property = s(g, "property").unwrap_or("").to_string();
                let mut value: Option<&J> = Some(value);
                if g.has("which_property") {
                    match value {
                        Some(v) if v.has("property") => {
                            property = s(v, "property").unwrap_or("").to_string();
                            value = v.get("value");
                        }
                        _ => {
                            x.wrong.push(format!("part {part:?} names no property"));
                            continue;
                        }
                    }
                } else if value.map(|v| v.has("property")).unwrap_or(false) {
                    x.wrong.push(format!("part {part:?} names a property, and its kind names one already"));
                    continue;
                }
                if matches!(value, Some(J::Arr(_))) != is_true(g.get("many")) {
                    x.wrong.push(format!("part {part:?} takes a list or one value, not the other"));
                    continue;
                }
                x.record(&i, &property, value, s(g, "mode"), &format!("part {part:?}"))?;
            }
            for (part, g) in given {
                if s(g, "entity") == Some(name.as_str()) && is_true(g.get("required")) && get(pairs(one.get("given")), part).is_none() {
                    x.wrong.push(format!("{i:?}: the required part {part:?} is missing"));
                }
            }
            for (property, f) in pairs(get(fixed, name)) {
                let value = f.get("value");
                let what = format!("fixed fact {name}.{property}");
                if let Some(other) = value.and_then(|v| s(v, "entity")) {
                    for o in related(&i, other) {
                        x.record(&i, property, Some(&obj(vec![("entity", J::s(&o))])), s(f, "mode"), &what)?;
                    }
                } else if let Some(who) = value.and_then(|v| s(v, "call")) {
                    let person = if who == "actor" { s(x.call, "actor") } else { s(x.call, "approver").or_else(|| s(x.call, "actor")) };
                    match person {
                        None => x.wrong.push(format!("{what}: the call names no actor")),
                        Some(p) => x.record(&i, property, Some(&obj(vec![("entity", J::s(p))])), s(f, "mode"), &what)?,
                    }
                } else {
                    x.record(&i, property, value, s(f, "mode"), &what)?;
                }
            }
        }
    }
    for (name, _) in fixed {
        if get(declared, name).is_none() {
            x.wrong.push(format!("a fixed fact is about {name:?}, which is not an entity of this kind"));
        }
    }
    if x.stored.iter().any(|f| matches!(f.kind, Some("correction" | "retraction"))) && !x.call.has("reason") {
        x.wrong.push("an action that corrects or retracts names a reason".into());
    }
    let mut rows = Vec::new();
    for f in x.stored.iter().filter(|_| x.on.is_none()) {
        let mut row: Vec<(&str, J)> = vec![("entity", J::s(&f.entity)), ("property", J::s(&f.property))];
        if let Some(v) = &f.value {
            row.push(("value", v.clone()));
        }
        let many = f.property != "type" && x.property(&f.property)?.1;
        let mark = match f.kind {
            Some("ending") => Some("ended"),
            Some("correction") => Some("corrected"),
            Some("retraction") => Some("retracted"),
            _ => None,
        };
        if let Some(m) = mark {
            row.push((m, J::Bool(true)));
            if many {
                row.retain(|(k, _)| *k != "value");
                if let Some(v) = f.target.and_then(|t| x.run.written[t].clone()) {
                    row.push(("value", v));
                }
            }
        } else if f.kind.is_none() && many {
            row.push(("added", J::Bool(true)));
        }
        rows.push(obj(row));
    }
    let wrong = std::mem::take(&mut x.wrong);
    let stored = std::mem::take(&mut x.stored);
    Ok((rows, stored, wrong))
}

/// The facts a call records, as facts of the action `index`.
pub fn push_facts(run: &mut Run, stored: &[Stored], recorded: Instant, index: usize) -> R<()> {
    let first = run.facts.len();
    for (f, s) in facts_of(run, stored, recorded, index, first)?.into_iter().zip(stored) {
        run.facts.push(f);
        run.written.push(s.value.clone());
    }
    Ok(())
}

/// The facts a call records, as facts of the action `index`, the first at
/// position `first`.
pub fn facts_of(run: &mut Run, stored: &[Stored], recorded: Instant, index: usize, first: usize) -> R<Vec<Fact>> {
    let (set, module) = (run.set, run.module);
    let mut out = Vec::new();
    for f in stored {
        let entity = run.entity_named(&f.entity)?;
        let (prop, value) = if f.property == "type" {
            let c = set.find(module, f.value.as_ref().and_then(|v| s(v, "concept")).unwrap_or(""), Want::Concept)?;
            (TYPE_PROPERTY.to_string(), Value::Concept(Rc::from(set.pool.address(c))))
        } else {
            let p = set.find(module, &f.property, Want::Any)?;
            let v = match &f.value {
                Some(v) => run.parse_value(v, p)?,
                None => Value::Empty,
            };
            (set.pool.address(p), v)
        };
        let order = first + out.len() + 1;
        out.push(Fact {
            entity,
            prop,
            value,
            valid: f.valid.clone(),
            recorded,
            kind: f.kind.unwrap_or("statement").to_string(),
            target: f.target,
            label: None,
            order,
            action: index,
        });
    }
    Ok(out)
}

fn bag(rows: &[J]) -> Vec<String> {
    let mut b: Vec<String> = rows.iter().map(canonical).collect();
    b.sort();
    b
}

/// An example of the kind `call`. `whole`: the document declares what
/// applies to its concepts, so the action the call becomes is checked by the
/// write gate (as step 2 judged it by the reference calculator).
pub fn run_call<'a>(set: &'a Set<'a>, module: usize, name: &str, card: &'a J, whole: bool) -> J {
    let mut recorded_rows = J::Arr(vec![]);
    let mut rejections = J::Null;
    let mut ok = false;
    let mut answers = Vec::new();
    let status = (|| -> R<&'static str> {
        let call = card.get("call").unwrap();
        let mut run = Run::new(set, module, card)?;
        if card.has("facts") {
            run.load_facts(name, card)?;
        }
        let kind_name = s(call, "action_kind").unwrap_or("");
        let kind = match set.find_optional(module, kind_name)? {
            Some(at) if set.pool.item(at).kind == Kind::System("action_kind".into()) => &set.pool.item(at).card,
            _ => return Err(Fail::Notation(format!("{kind_name} is not a kind of action"))),
        };
        let (rows, stored, wrong) = expand(&mut run, kind, call)?;
        if !wrong.is_empty() {
            if std::env::var("CORE_DEBUG").is_ok() {
                eprintln!("{name}: {wrong:?}");
            }
            return Ok("does not fit");
        }
        let mut sorted = rows.clone();
        sorted.sort_by_key(canonical);
        recorded_rows = J::Arr(sorted);
        let result = call.get("result").unwrap_or(&J::Null);
        let rows_ok = match result.get("recorded") {
            Some(J::Arr(expected)) => bag(&rows) == bag(expected),
            _ => true,
        };
        if !whole {
            ok = result.has("recorded") && rows_ok;
            return Ok("ran");
        }
        let recorded = run.to_instant(s(call, "recorded").unwrap_or(""))?;
        let (actor, approver) = actor_of(&mut run, call)?;
        run.actions.push(Action { recorded, actor: actor.clone(), approver: approver.clone() });
        let index = run.actions.len() - 1;
        let n_before = run.facts.len();
        push_facts(&mut run, &stored, recorded, index)?;
        let p = parts(&mut run, call, actor, approver)?;
        let before = Store::new(run.facts[..n_before].to_vec(), run.actions.clone(), run.zone);
        let after = Store::new(run.facts.clone(), run.actions.clone(), run.zone);
        let action = run.actions[index].clone();
        let r = check(set, &before, &after, n_before, &action, p)?;
        rejections = neutral_rejections(&r);
        let accepted = if result.has("rejected_by") { result.clone() } else { obj(vec![("accepted", J::Bool(true))]) };
        let action_ok = action_as_expected(&mut run, &r, &accepted)?;
        ok = action_ok && (result.has("rejected_by") || rows_ok);
        if action_ok {
            answers = ask_all(set, &run, &after, arr(card.get("questions")))?;
        }
        Ok("ran")
    })();
    finish(name, status, vec![("recorded", recorded_rows), ("rejections", rejections), ("as_expected", J::Bool(ok)), ("answers", J::Arr(answers))])
}

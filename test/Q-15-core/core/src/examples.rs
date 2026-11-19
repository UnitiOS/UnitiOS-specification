//! Runs the examples of a module, as the reference calculator's `examples.py`
//! runs them (08 §2.4, appendix A §2.9): each in a fact store of its own
//! (PROOF-8), local ids as identifiers (PROOF-31). Each answer is written in
//! a neutral form, the same the Python tool writes for the reference.

use crate::eval::*;
use crate::json::{obj, J};
use crate::link::{At, Want};
use crate::model::Kind;
use crate::store::*;
use crate::value::*;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Run<'a> {
    pub set: &'a Set<'a>,
    pub module: usize,
    pub zone: i64,
    pub entities: HashMap<String, Rc<str>>,
    pub entity_order: Vec<String>,
    pub labels: HashMap<String, usize>,
    pub facts: Vec<Fact>,
    pub actions: Vec<Action>,
    visited: Vec<String>,
}

fn s<'j>(x: &'j J, k: &str) -> Option<&'j str> {
    x.get(k).and_then(|v| v.as_str())
}

fn local_id(name: &str) -> bool {
    let mut c = name.chars();
    matches!(c.next(), Some('a'..='z')) && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_')
}

pub fn example_actor() -> Rc<str> {
    Rc::from("‹example actor›")
}

impl<'a> Run<'a> {
    pub fn new(set: &'a Set<'a>, module: usize, card: &J) -> R<Run<'a>> {
        let zone = match s(card, "zone") {
            Some(z) => parse_offset(z)?,
            None => 0, // PROOF-29
        };
        Ok(Run {
            set,
            module,
            zone,
            entities: HashMap::new(),
            entity_order: Vec::new(),
            labels: HashMap::new(),
            facts: Vec::new(),
            actions: Vec::new(),
            visited: Vec::new(),
        })
    }

    pub fn to_instant(&self, text: &str) -> R<Instant> {
        Ok(crate::ops::instant_of(&parse_time(text)?, self.zone))
    }

    pub fn entity_named(&mut self, name: &str) -> R<Rc<str>> {
        if !local_id(name) {
            return Err(Fail::Notation(format!("local id is not valid: {name:?}")));
        }
        if let Some(e) = self.entities.get(name) {
            return Ok(e.clone());
        }
        let e: Rc<str> = Rc::from(name);
        self.entities.insert(name.to_string(), e.clone());
        self.entity_order.push(name.to_string());
        Ok(e)
    }

    /// The starting facts of an example: `as_in` another, or `recorded`.
    pub fn load_facts(&mut self, name: &str, card: &J) -> R<()> {
        let address = format!("{}/{}", self.set.pool.modules[self.module].address, name);
        self.visited.push(address);
        let f = card.get("facts").ok_or_else(|| Fail::Notation(format!("{name}: example without facts (PROOF-2)")))?;
        let mut recorded = None;
        if let Some(other) = s(f, "as_in") {
            let at = self.set.find(self.module, other, Want::Any)?;
            if self.set.pool.item(at).kind != Kind::Example {
                return Err(Fail::Notation(format!("{other} is not an example")));
            }
            let oa = self.set.pool.address(at);
            if self.visited.contains(&oa) {
                return Err(Fail::Notation(format!("facts as in loops at {oa}")));
            }
            let other_card = self.set.pool.item(at).card.clone();
            let saved = (self.zone, self.module);
            self.zone = match s(&other_card, "zone") {
                Some(z) => parse_offset(z)?,
                None => 0,
            };
            self.module = at.m;
            self.load_facts(&self.set.pool.item(at).name.clone(), &other_card)?;
            (self.zone, self.module) = saved;
        } else if let Some(r) = s(f, "recorded") {
            recorded = Some(self.to_instant(r)?);
        }
        let rows = f.get("rows").and_then(|r| r.as_arr()).cloned().unwrap_or_default();
        for row in &rows {
            let fact = self.fact(row, recorded, None)?;
            self.facts.push(fact);
        }
        Ok(())
    }

    /// One fact (appendix A §2.9, NOTATION-18). `action`: the action a fact
    /// of an action belongs to; None for a starting fact.
    pub fn fact(&mut self, row: &J, recorded: Option<Instant>, action: Option<usize>) -> R<Fact> {
        let label = s(row, "label").map(|l| l.to_string());
        let entity = self.entity_named(s(row, "entity").unwrap_or(""))?;
        let valid_text = s(row, "valid").ok_or_else(|| Fail::Notation("a fact MUST name its valid time (NOTATION-18)".into()))?;
        let valid = parse_time(valid_text)?;
        let recorded = match action {
            Some(a) => {
                if row.has("recorded") {
                    return Err(Fail::Notation("an action fact uses the recorded time of its action".into()));
                }
                self.actions[a].recorded
            }
            None => match s(row, "recorded") {
                Some(r) => self.to_instant(r)?,
                None => recorded.ok_or_else(|| Fail::Notation("a fact MUST name its recorded time (NOTATION-18)".into()))?,
            },
        };
        let action_index = match action {
            Some(a) => a,
            None => {
                self.actions.push(Action { recorded, actor: example_actor(), approver: None });
                self.actions.len() - 1
            }
        };
        let kind = s(row, "kind").unwrap_or("statement").to_string();
        let target = match s(row, "target") {
            Some(t) => Some(*self.labels.get(t).ok_or_else(|| Fail::Notation(format!("target {t} is not known; give it a label")))?),
            None => None,
        };
        let value_json = row.get("value");
        if action.is_none() && is_value_kind(&kind) != value_json.is_some() {
            return Err(Fail::Notation(format!("{kind}: FACT-2")));
        }
        let property = s(row, "property").unwrap_or("");
        let (address, value) = if property == "type" {
            let v = match value_json {
                Some(v) => {
                    let c = self.set.find(self.module, s(v, "concept").unwrap_or(""), Want::Concept)?;
                    Value::Concept(Rc::from(self.set.pool.address(c)))
                }
                None => Value::Empty,
            };
            (TYPE_PROPERTY.to_string(), v)
        } else {
            let p = self.set.find(self.module, property, Want::Any)?;
            if self.set.pool.item(p).kind != Kind::Property {
                return Err(Fail::Notation(format!("{property} is not property (CALC-5)")));
            }
            let v = match value_json {
                Some(v) => self.parse_value(v, p)?,
                None => Value::Empty,
            };
            (self.set.pool.address(p), v)
        };
        if let Some(t) = target {
            let tf = &self.facts[t];
            if action.is_none() && (tf.entity != entity || tf.prop != address) {
                return Err(Fail::Notation("target is about another entity or property (FACT-9)".into()));
            }
            if action.is_none()
                && matches!(kind.as_str(), "replacement" | "ending")
                && crate::ops::instant_of(&valid, self.zone).us <= crate::ops::instant_of(&tf.valid, self.zone).us
            {
                return Err(Fail::Notation(format!("{kind} MUST be valid after its target (FACT-10)")));
            }
        }
        let order = self.facts.len() + 1;
        if let Some(l) = &label {
            if self.labels.contains_key(l) {
                return Err(Fail::Notation(format!("label {l} is used twice")));
            }
            self.labels.insert(l.clone(), self.facts.len());
        }
        Ok(Fact { entity, prop: address, value, valid, recorded, kind, target, label, order, action: action_index })
    }

    fn written(v: &J) -> String {
        for k in ["choice", "entity", "concept", "text"] {
            if let Some(x) = s(v, k) {
                return x.to_string();
            }
        }
        String::new()
    }

    /// The value, read as its property's value type (appendix A §2.9).
    fn parse_value(&mut self, v: &J, prop: At) -> R<Value> {
        let vt = self.set.pool.item(prop).value_type.clone().unwrap();
        match vt.type_name.as_str() {
            "number" => {
                if let Some(n) = s(v, "number") {
                    let x = crate::model::decimal(n).map_err(Fail::Notation)?;
                    let u = match v.get("unit") {
                        Some(u) => unit_from_json(u)?,
                        None => Unit::default(),
                    };
                    return Ok(Value::Num(x, u));
                }
                if let Some(p) = s(v, "percent") {
                    let x = crate::model::decimal(p).map_err(Fail::Notation)?;
                    return Ok(Value::num(x / q(100)));
                }
                Err(Fail::Notation("a number is expected".into()))
            }
            "text" => match s(v, "text") {
                Some(t) => Ok(Value::text(t, s(v, "lang"))),
                None => Err(Fail::Notation("text is written between quotation marks".into())),
            },
            "yes_no" => match v.get("yes_no") {
                Some(J::Bool(b)) => Ok(Value::Bool(*b)),
                _ => Err(Fail::Notation("write yes or no".into())),
            },
            "date" | "instant" => {
                let t = match s(v, "date").or_else(|| s(v, "instant")) {
                    Some(t) => parse_time(t)?,
                    None => return Err(Fail::Notation("a time is expected".into())),
                };
                if matches!(t, Value::Instant(_)) != (vt.type_name == "instant") {
                    return Err(Fail::Notation(format!("value type {}", vt.type_name)));
                }
                Ok(t)
            }
            "choice" => {
                let mut text = Self::written(v);
                if self.set.find_optional(self.module, &text)?.is_none() {
                    if let Ok(Value::Choice(a)) = parse_unit(&text).and_then(|u| crate::ops::unit_as_choice(&u)) {
                        text = a.to_string();
                    }
                }
                let p = self.set.find(self.module, &text, Want::Any)?;
                if self.set.pool.item(p).kind != Kind::Choice {
                    return Err(Fail::Notation(format!("{text} is not a choice")));
                }
                let list = self.set.pool.choice_list_of(p).map_err(Fail::Notation)?;
                let want = self.set.find(prop.m, vt.to.as_deref().unwrap_or(""), Want::ChoiceList)?;
                if list != want {
                    return Err(Fail::Notation(format!("{text} is not a choice of its list (VALUE-14)")));
                }
                Ok(Value::Choice(Rc::from(self.set.pool.address(p))))
            }
            _ => Ok(Value::Entity(self.entity_named(&Self::written(v))?)),
        }
    }

    pub fn env(&self, t: Value) -> Env<'a> {
        let names = self.entities.iter().map(|(k, v)| (k.clone(), Slot::V(Value::Entity(v.clone())))).collect();
        Env { t, module: self.module, this: None, names: Rc::new(names), rule: None }
    }

    /// The result of a question; not computable is a result.
    pub fn ask(&self, ev: &Ev<'a>, q: &'a J) -> R<Value> {
        let entity = s(q, "entity").unwrap_or("");
        let e = self
            .entities
            .get(entity)
            .cloned()
            .ok_or_else(|| Fail::Notation("a question is written entity.property with a local id".into()))?;
        let t = parse_time(s(q, "T").unwrap_or(""))?;
        let env = self.env(t.clone());
        let args = match q.get("args").and_then(|a| a.as_arr()) {
            Some(a) => Some(a.iter().map(|x| ev.evaluate(x, &env).map(Slot::V)).collect::<R<Vec<_>>>()?),
            None => None,
        };
        ev.read_property(&e, s(q, "property").unwrap_or(""), args, &t, self.module, true)
    }

    /// The written result, as a value, for an exact comparison (08 §2.4).
    pub fn expected(&self, node: &'a J) -> R<Value> {
        let store = Store::new(vec![], vec![], self.zone);
        let ev = Ev::new(self.set, &store, Instant { us: 0, off: 0 });
        ev.evaluate(node, &self.env(Value::Empty))
    }
}

/// Exactly equal (examples.py `_same`): a number with its unit; a
/// collection regardless of order.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Coll(x, _), Value::Coll(y, _)) => {
            let mut remaining: Vec<&Value> = y.iter().collect();
            for m in x.iter() {
                match remaining.iter().position(|n| same(m, n)) {
                    Some(k) => {
                        remaining.remove(k);
                    }
                    None => return false,
                }
            }
            remaining.is_empty()
        }
        (Value::Record(x), Value::Record(y)) => {
            let mut nx: Vec<&String> = x.iter().map(|p| &p.0).collect();
            let mut ny: Vec<&String> = y.iter().map(|p| &p.0).collect();
            nx.sort();
            ny.sort();
            nx == ny && x.iter().all(|(k, v)| same(v, &y.iter().find(|p| &p.0 == k).unwrap().1))
        }
        _ => std::mem::discriminant(a) == std::mem::discriminant(b) && py_eq(a, b),
    }
}

/// Whether the result is the one written (examples.py `_compare_result`).
pub fn as_expected<'a>(run: &Run<'a>, result: &R<Value>, expected: &'a J) -> R<bool> {
    if let Some(k) = s(expected, "not_computable") {
        return Ok(matches!(result, Err(Fail::NC(kind, _)) if kind == k));
    }
    let value = match result {
        Err(_) => return Ok(false),
        Ok(v) => v,
    };
    if expected.has("empty") {
        return Ok(value.is_empty());
    }
    let node = expected.get("value").ok_or_else(|| Fail::Notation("a result is written".into()))?;
    Ok(same(&run.expected(node)?, value))
}

// --- The neutral form of an answer ---------------------------------------------------------

pub fn neutral(v: &Value) -> J {
    match v {
        Value::Empty => obj(vec![("empty", J::Bool(true))]),
        Value::Bool(b) => obj(vec![("yes_no", J::Bool(*b))]),
        Value::Num(x, u) => {
            let mut parts = vec![("number", J::s(&format!("{}/{}", x.numer(), x.denom())))];
            if !u.dimensionless() {
                parts.push(("unit", J::Obj(u.0.iter().map(|(c, p)| (c.clone(), J::s(&p.to_string()))).collect())));
            }
            obj(parts)
        }
        Value::Text(t, l) => {
            let mut parts = vec![("text", J::s(t))];
            if let Some(l) = l {
                parts.push(("lang", J::s(l)));
            }
            obj(parts)
        }
        Value::Date(d) => obj(vec![("date", J::s(&d.iso()))]),
        Value::Instant(i) => obj(vec![("instant", J::s(&i.us.to_string()))]),
        Value::Choice(c) => obj(vec![("choice", J::s(c))]),
        Value::Entity(e) => obj(vec![("entity", J::s(e))]),
        Value::Concept(c) => obj(vec![("concept", J::s(c))]),
        Value::Record(parts) => obj(vec![("record", J::Obj(parts.iter().map(|(k, v)| (k.clone(), neutral(v))).collect()))]),
        Value::Coll(m, ordered) => {
            let mut members: Vec<J> = m.iter().map(neutral).collect();
            if !ordered {
                members.sort_by_key(crate::json::canonical);
                return obj(vec![("unordered", J::Arr(members))]);
            }
            obj(vec![("ordered", J::Arr(members))])
        }
        Value::Range(r) => obj(vec![("range", J::Arr(vec![neutral(&r.0), neutral(&r.1)]))]),
    }
}

pub fn neutral_result(r: &R<Value>) -> J {
    match r {
        Ok(v) => obj(vec![("value", neutral(v))]),
        Err(Fail::NC(k, _)) => obj(vec![("not_computable", J::s(k))]),
        Err(Fail::Notation(_)) => obj(vec![("error", J::s("notation error"))]),
        Err(Fail::NotDefined(_)) => obj(vec![("error", J::s("not defined"))]),
        Err(Fail::Limit(_)) => obj(vec![("error", J::s("calculator limit"))]),
    }
}

pub fn status_of(e: &Fail) -> &'static str {
    match e {
        Fail::Notation(_) | Fail::NC(..) => "notation error",
        Fail::NotDefined(_) => "not defined",
        Fail::Limit(_) => "calculator limit",
    }
}

/// One compute example, run: its status and the answer to each question.
pub fn run_compute<'a>(set: &'a Set<'a>, module: usize, name: &str, card: &'a J) -> J {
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
        let questions: &'a [J] = card.get("questions").and_then(|q| q.as_arr()).map(|a| a.as_slice()).unwrap_or(&[]);
        if questions.len() != 1 {
            return Err(Fail::Notation("a compute example holds one ask and one result".into()));
        }
        let store = Store::new(run.facts.clone(), run.actions.clone(), run.zone);
        for qn in questions {
            let r_time = run.to_instant(s(qn, "R").unwrap_or(""))?;
            let ev = Ev::new(set, &store, r_time);
            let result = run.ask(&ev, qn);
            if let Err(e) = &result {
                if !matches!(e, Fail::NC(..)) {
                    return Err(e.clone());
                }
            }
            let ok = match qn.get("result") {
                Some(x) => as_expected(&run, &result, x)?,
                None => false,
            };
            answers.push(neutral_result(&result).with("as_expected", J::Bool(ok)));
        }
        Ok("ran")
    })();
    let status = match status {
        Ok(s) => s,
        Err(e) => {
            if std::env::var("CORE_DEBUG").is_ok() {
                eprintln!("{name}: {e:?}");
            }
            status_of(&e)
        }
    };
    obj(vec![("example", J::s(name)), ("status", J::s(status)), ("answers", J::Arr(answers))])
}

/// The sweep: every recorded property and every computed property without
/// parameters, of the example's module and the modules it uses, asked of
/// every entity of the example at the T and R of its question. No result is
/// written for these; the core's answer must be the reference's.
pub fn sweep<'a>(set: &'a Set<'a>, module: usize, name: &str, card: &'a J) -> Option<J> {
    if s(card, "status") == Some("replaced") {
        return None;
    }
    let mut run = Run::new(set, module, card).ok()?;
    run.load_facts(name, card).ok()?;
    let qn = card.get("questions").and_then(|q| q.as_arr()).and_then(|a| a.first())?;
    let t = parse_time(s(qn, "T")?).ok()?;
    let r_time = run.to_instant(s(qn, "R")?).ok()?;
    let store = Store::new(run.facts.clone(), run.actions.clone(), run.zone);
    let pool = set.pool;
    let mut scope = vec![module];
    scope.extend(pool.used(module).ok()?);
    let mut names: Vec<String> = Vec::new();
    for &m in &scope {
        for it in &pool.modules[m].content {
            let asked = match &it.kind {
                Kind::Property => true,
                Kind::Rule(k) => k == "computed" && it.parameters.is_empty(),
                _ => false,
            };
            if asked {
                names.push(format!("{}/{}", pool.modules[m].address, it.name));
            }
        }
    }
    names.sort();
    let mut entities: Vec<&String> = run.entities.keys().collect();
    entities.sort();
    let mut out = Vec::new();
    for e in entities {
        for p in &names {
            let ev = Ev::new(set, &store, r_time);
            let result = ev.read_property(&run.entities[e], p, None, &t, module, true);
            out.push(obj(vec![("entity", J::s(e)), ("property", J::s(p)), ("result", neutral_result(&result))]));
        }
    }
    Some(obj(vec![("example", J::s(name)), ("sweep", J::Arr(out))]))
}

//! Rules read as data. `rules.json` is read into trees; field names are
//! resolved to slot numbers once (a small "linker"); the evaluator walks the
//! tree for every value. No rule is written in the code.

use crate::num::{Arith, Num, Raw};
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CmpOp {
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
}

#[derive(Debug)]
pub enum Node {
    Const(Num),
    Field(u32),
    Parent(u32),
    Acc,
    Add(Box<[Node]>),
    Mul(Box<[Node]>),
    Sub(Box<Node>, Box<Node>),
    Div(Box<Node>, Box<Node>),
    Cmp(CmpOp, Box<Node>, Box<Node>),
    And(Box<[Node]>),
    Or(Box<[Node]>),
    Not(Box<Node>),
    If(Box<Node>, Box<Node>, Box<Node>),
    /// A bounded iteration: `step` is applied `times` times, starting at `init`.
    Iterate { times: Box<Node>, init: Box<Node>, step: Box<Node>, lazy: bool },
    /// Inside a step: a part that does not read the running value.
    Invariant(Box<Node>),
}

pub enum RuleKind {
    Formula(Node),
    Sum { of: u32 },
    Condition(Node),
}

pub struct Rule {
    pub out: u32,
    pub kind: RuleKind,
}

pub struct Model {
    pub slots: HashMap<String, Vec<String>>,
    pub rules: HashMap<String, Rule>,
}

impl Model {
    pub fn slot(&self, kind: &str, field: &str) -> u32 {
        self.slots[kind].iter().position(|f| f == field).unwrap_or_else(|| panic!("no field {kind}.{field}")) as u32
    }
    pub fn formula(&self, name: &str) -> &Node {
        match &self.rules[name].kind {
            RuleKind::Formula(n) | RuleKind::Condition(n) => n,
            RuleKind::Sum { .. } => panic!("{name} is a sum"),
        }
    }
    pub fn sum_of(&self, name: &str) -> u32 {
        match &self.rules[name].kind {
            RuleKind::Sum { of } => *of,
            _ => panic!("{name} is not a sum"),
        }
    }
}

struct Linker<'a> {
    fields: &'a HashMap<String, Vec<String>>,
    parent: &'a HashMap<String, String>,
    lazy: bool,
}

impl Linker<'_> {
    fn slot(&self, kind: &str, field: &str) -> Result<u32, String> {
        self.fields
            .get(kind)
            .and_then(|f| f.iter().position(|x| x == field))
            .map(|p| p as u32)
            .ok_or_else(|| format!("unknown field {kind}.{field}"))
    }

    fn args(&self, v: &Value, kind: &str) -> Result<Vec<Node>, String> {
        v.get("args")
            .and_then(Value::as_array)
            .ok_or("missing args")?
            .iter()
            .map(|a| self.link(a, kind))
            .collect()
    }

    fn link(&self, v: &Value, kind: &str) -> Result<Node, String> {
        if let Some(c) = v.get("const") {
            // Numbers are written as text, so that none is read as a binary float.
            return Num::parse(c.as_str().ok_or("a constant must be text")?).map(Node::Const);
        }
        if let Some(f) = v.get("field").and_then(Value::as_str) {
            return match v.get("of").and_then(Value::as_str) {
                None => Ok(Node::Field(self.slot(kind, f)?)),
                Some("parent") => {
                    let p = self.parent.get(kind).ok_or_else(|| format!("{kind} has no parent"))?;
                    Ok(Node::Parent(self.slot(p, f)?))
                }
                Some(x) => Err(format!("unknown source {x}")),
            };
        }
        if v.get("acc").and_then(Value::as_bool) == Some(true) {
            return Ok(Node::Acc);
        }
        let op = v.get("op").and_then(Value::as_str).ok_or_else(|| format!("unknown node {v}"))?;
        if op == "iterate" {
            let part = |k: &str| v.get(k).ok_or_else(|| format!("iterate without {k}")).and_then(|x| self.link(x, kind));
            let step = mark_invariants(part("step")?);
            return Ok(Node::Iterate {
                times: Box::new(part("times")?),
                init: Box::new(part("init")?),
                step: Box::new(step),
                lazy: self.lazy,
            });
        }
        let mut a = self.args(v, kind)?;
        let n = a.len();
        let need = |k: usize| if n == k { Ok(()) } else { Err(format!("{op} takes {k} arguments, got {n}")) };
        let cmp = |a: &mut Vec<Node>, c: CmpOp| {
            let r = a.pop().unwrap();
            Node::Cmp(c, Box::new(a.pop().unwrap()), Box::new(r))
        };
        Ok(match op {
            "add" => Node::Add(a.into()),
            "mul" => Node::Mul(a.into()),
            "and" => Node::And(a.into()),
            "or" => Node::Or(a.into()),
            "sub" | "div" => {
                need(2)?;
                let r = Box::new(a.pop().unwrap());
                let l = Box::new(a.pop().unwrap());
                if op == "sub" { Node::Sub(l, r) } else { Node::Div(l, r) }
            }
            "not" => {
                need(1)?;
                Node::Not(Box::new(a.pop().unwrap()))
            }
            "if" => {
                need(3)?;
                let e = Box::new(a.pop().unwrap());
                let t = Box::new(a.pop().unwrap());
                Node::If(Box::new(a.pop().unwrap()), t, e)
            }
            "gt" | "ge" | "lt" | "le" | "eq" | "ne" => {
                need(2)?;
                let c = match op {
                    "gt" => CmpOp::Gt,
                    "ge" => CmpOp::Ge,
                    "lt" => CmpOp::Lt,
                    "le" => CmpOp::Le,
                    "eq" => CmpOp::Eq,
                    _ => CmpOp::Ne,
                };
                cmp(&mut a, c)
            }
            _ => return Err(format!("unknown operation {op}")),
        })
    }
}

fn uses_acc(n: &Node) -> bool {
    match n {
        Node::Acc => true,
        Node::Const(_) | Node::Field(_) | Node::Parent(_) => false,
        Node::Add(a) | Node::Mul(a) | Node::And(a) | Node::Or(a) => a.iter().any(uses_acc),
        Node::Sub(l, r) | Node::Div(l, r) | Node::Cmp(_, l, r) => uses_acc(l) || uses_acc(r),
        Node::Not(x) | Node::Invariant(x) => uses_acc(x),
        Node::If(c, t, e) => uses_acc(c) || uses_acc(t) || uses_acc(e),
        Node::Iterate { .. } => false,
    }
}

/// Wraps the largest parts of a step that do not read the running value, so
/// that they are computed in reduced numbers and stay small.
fn mark_invariants(n: Node) -> Node {
    if !uses_acc(&n) {
        return match n {
            Node::Const(_) | Node::Field(_) | Node::Parent(_) => n,
            other => Node::Invariant(Box::new(other)),
        };
    }
    let many = |a: Box<[Node]>| a.into_vec().into_iter().map(mark_invariants).collect::<Vec<_>>().into_boxed_slice();
    let one = |x: Box<Node>| Box::new(mark_invariants(*x));
    match n {
        Node::Add(a) => Node::Add(many(a)),
        Node::Mul(a) => Node::Mul(many(a)),
        Node::And(a) => Node::And(many(a)),
        Node::Or(a) => Node::Or(many(a)),
        Node::Sub(l, r) => Node::Sub(one(l), one(r)),
        Node::Div(l, r) => Node::Div(one(l), one(r)),
        Node::Cmp(c, l, r) => Node::Cmp(c, one(l), one(r)),
        Node::Not(x) => Node::Not(one(x)),
        Node::If(c, t, e) => Node::If(one(c), one(t), one(e)),
        other => other,
    }
}

/// Reads `rules.json`. `lazy` chooses how a long iteration keeps its running
/// value: reduced at every step (false), or reduced once at the end (true).
pub fn load(text: &str, lazy: bool) -> Result<Model, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut fields = HashMap::new();
    let mut parent = HashMap::new();
    for (kind, def) in v["kinds"].as_object().ok_or("missing kinds")? {
        let f: Vec<String> = def["fields"]
            .as_array()
            .ok_or("missing fields")?
            .iter()
            .map(|x| x.as_str().unwrap_or_default().to_string())
            .collect();
        fields.insert(kind.clone(), f);
        if let Some(p) = def.get("parent").and_then(Value::as_str) {
            parent.insert(kind.clone(), p.to_string());
        }
    }
    let lk = Linker { fields: &fields, parent: &parent, lazy };
    let mut rules = HashMap::new();
    for r in v["rules"].as_array().ok_or("missing rules")? {
        let get = |k: &str| r.get(k).and_then(Value::as_str).ok_or_else(|| format!("rule without {k}"));
        let (name, on) = (get("name")?, get("on")?);
        let kind = match get("kind")? {
            "formula" => RuleKind::Formula(lk.link(&r["expr"], on)?),
            "condition" => RuleKind::Condition(lk.link(&r["expr"], on)?),
            "sum" => RuleKind::Sum { of: lk.slot(get("over")?, get("of")?)? },
            k => return Err(format!("unknown kind of rule {k}")),
        };
        rules.insert(name.to_string(), Rule { out: lk.slot(on, name)?, kind });
    }
    Ok(Model { slots: fields, rules })
}

/// Where the evaluator reads its inputs from.
pub trait Ctx {
    fn field(&self, slot: u32) -> &Num;
    fn parent(&self, slot: u32) -> &Num;
}

#[derive(Debug)]
pub enum EvalErr {
    DivByZero,
    Type,
    Times,
}

/// A number.
pub fn num<A: Arith, C: Ctx>(n: &Node, ctx: &C, acc: Option<&A>) -> Result<A, EvalErr> {
    Ok(match n {
        Node::Const(c) => A::from_num(c),
        Node::Field(s) => A::from_num(ctx.field(*s)),
        Node::Parent(s) => A::from_num(ctx.parent(*s)),
        Node::Acc => acc.ok_or(EvalErr::Type)?.dup(),
        Node::Add(a) => {
            let mut r = num(&a[0], ctx, acc)?;
            for x in &a[1..] {
                r = r.add(&num(x, ctx, acc)?);
            }
            r
        }
        Node::Mul(a) => {
            let mut r = num(&a[0], ctx, acc)?;
            for x in &a[1..] {
                r = r.mul(&num(x, ctx, acc)?);
            }
            r
        }
        Node::Sub(l, r) => num(l, ctx, acc)?.sub(&num(r, ctx, acc)?),
        Node::Div(l, r) => num(l, ctx, acc)?.div(&num(r, ctx, acc)?).ok_or(EvalErr::DivByZero)?,
        Node::If(c, t, e) => {
            if boolean(c, ctx, acc)? {
                num(t, ctx, acc)?
            } else {
                num(e, ctx, acc)?
            }
        }
        Node::Invariant(x) => A::from_num(&num::<Num, C>(x, ctx, None)?),
        Node::Iterate { times, init, step, lazy } => {
            let t = num::<Num, C>(times, ctx, None)?.as_i64().filter(|t| *t >= 0).ok_or(EvalErr::Times)?;
            let start = num::<Num, C>(init, ctx, None)?;
            let end = if *lazy {
                let mut a = Raw::from_num(&start);
                for _ in 0..t {
                    a = num::<Raw, C>(step, ctx, Some(&a))?;
                }
                a.into_num()
            } else {
                let mut a = start;
                for _ in 0..t {
                    a = num::<Num, C>(step, ctx, Some(&a))?;
                }
                a
            };
            A::from_num(&end)
        }
        Node::Cmp(..) | Node::And(_) | Node::Or(_) | Node::Not(_) => return Err(EvalErr::Type),
    })
}

/// A yes or no.
pub fn boolean<A: Arith, C: Ctx>(n: &Node, ctx: &C, acc: Option<&A>) -> Result<bool, EvalErr> {
    Ok(match n {
        Node::Cmp(op, l, r) => {
            let o = num(l, ctx, acc)?.cmp(&num(r, ctx, acc)?);
            match op {
                CmpOp::Gt => o == Ordering::Greater,
                CmpOp::Ge => o != Ordering::Less,
                CmpOp::Lt => o == Ordering::Less,
                CmpOp::Le => o != Ordering::Greater,
                CmpOp::Eq => o == Ordering::Equal,
                CmpOp::Ne => o != Ordering::Equal,
            }
        }
        Node::And(a) => {
            for x in a.iter() {
                if !boolean(x, ctx, acc)? {
                    return Ok(false);
                }
            }
            true
        }
        Node::Or(a) => {
            for x in a.iter() {
                if boolean(x, ctx, acc)? {
                    return Ok(true);
                }
            }
            false
        }
        Node::Not(x) => !boolean(x, ctx, acc)?,
        Node::If(c, t, e) => {
            if boolean(c, ctx, acc)? {
                boolean(t, ctx, acc)?
            } else {
                boolean(e, ctx, acc)?
            }
        }
        _ => return Err(EvalErr::Type),
    })
}

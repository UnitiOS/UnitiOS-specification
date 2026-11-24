//! The checks of a well-formed document — the compiler's checks of form,
//! written from the draft format (test/Q-15-module-format/format.md) as
//! `document.check` applies it. Every problem is reported at once, as data:
//! the path of the part that is wrong. The order does not matter.

use crate::json::{canonical, J};
use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

type F<'a> = &'a dyn Fn(&mut C, &str, &J);

pub struct C {
    pub problems: Vec<String>,
    in_read_rule: bool,
    in_may_see: bool,
}

const FORMS: [&str; 15] = [
    "concept", "property", "choice_list", "choice", "computed", "helper", "constraint", "contribution", "example",
    "action_kind", "reaction", "outgoing_mapping", "incoming_mapping", "read_rule", "agent_workflow",
];
const READ_VALUES: [&str; 2] = ["reader", "question_time"];
const WORKFLOW_VALUES: [&str; 2] = ["subject", "subject_key"];
const WINDOWS: [&str; 3] = ["day", "week", "month"];
const REFUSALS: [&str; 10] = [
    "not_in_may_do", "proposal_only", "own_setting", "setting_not_named", "task_life", "actions_per_task",
    "actions_per_period", "only_for", "value_per_action", "total_per_task",
];
const CHANNELS: [&str; 2] = ["http", "email"];
const TIME_FORMATS: [&str; 4] = ["iso_date", "iso_instant", "unix_seconds", "unix_milliseconds"];
const REJECTIONS: [&str; 10] = [
    "not_readable", "no_mapping", "several_mappings", "field_missing", "not_a_value", "not_a_number", "not_a_time",
    "unknown_code", "entity_not_found", "several_entities",
];
const MESSAGE_KINDS: [&str; 3] = ["message_in", "message_out", "answer"];
const LATE: [&str; 2] = ["fire_marked", "skip"];
const CONSEQUENCES: [&str; 3] = ["action_kind", "mapping", "workflow"];
const ENTITY_STATES: [&str; 3] = ["new", "existing", "existing_or_new"];
const MODES: [&str; 4] = ["add", "end", "correct", "retract"];
const CALL_VALUES: [&str; 2] = ["actor", "responsible"];
const ROW_MARKS: [&str; 4] = ["added", "ended", "corrected", "retracted"];
const WHICH_PROPERTY: [&str; 2] = ["setting", "any"];
const VALUE_TYPES: [&str; 7] = ["text", "number", "yes_no", "date", "instant", "choice", "reference"];
const INTERMEDIATE_TYPES: [&str; 3] = ["collection", "record", "range"];
const DIRECTIONS: [&str; 4] = ["increase", "decrease", "no_direction", "position"];
const BRIDGES: [&str; 4] = ["same_as", "broader", "narrower", "similar"];
const FACT_KINDS: [&str; 5] = ["replacement", "ending", "correction", "retraction", "redaction"];
const BINARY: [&str; 13] = [
    "add", "subtract", "multiply", "divide", "equal", "not_equal", "less", "at_most", "greater", "at_least", "in", "and", "or",
];
const CORE_OPERATIONS: [&str; 27] = [
    "all", "single", "count", "exists", "unit_of", "before_action", "each", "each_merged", "group", "sum", "min", "max",
    "all_match", "any_match", "power", "floor_multiple", "range", "overlap", "at", "append", "difference", "span", "split",
    "history", "convert", "not_computable", "fold",
];
const NAMED_ARGUMENTS: [&str; 7] = ["by", "of", "step", "in", "to", "order_by", "initial"];
const EXTENSION_ARGUMENTS: [&str; 6] = ["until", "limit", "from", "count", "with", "descending"];
const ACTION_PARTS: [&str; 3] = ["kind", "task", "on_behalf_of"];
const EXAMPLE_KINDS: [&str; 10] = ["compute", "accept", "reject", "call", "react", "sees", "agent", "message_in", "message_out", "answer"];

/// The form of an extension operation, if it is one.
fn extension_of(name: &str) -> Option<&'static str> {
    match name {
        "iterate" => Some("iterate"),
        "length" | "cut" | "join" | "contains" | "text" => Some("text_operations"),
        "root" | "exp" | "ln" | "sin" | "cos" | "atan" | "pi" => Some("functions"),
        "filter" => Some("order_and_filter"),
        _ => None,
    }
}
const EXTENSION_NAMES: [&str; 14] = [
    "iterate", "length", "cut", "join", "contains", "text", "root", "exp", "ln", "sin", "cos", "atan", "pi", "filter",
];
const KNOWN_FORMS: [&str; 25] = [
    "module", "applies_to", "formula", "setting", "concept", "property", "choice_list", "choice", "computed", "helper",
    "constraint", "contribution", "example", "action_kind", "reaction", "outgoing_mapping", "incoming_mapping",
    "read_rule", "agent_workflow", "iterate", "text_operations", "functions", "order_and_filter", "action_parts",
    "ordered_choices",
];

// --- Patterns, matched as Python's re.match with `$` does: a final newline is allowed.

fn py_full(s: &str, f: impl Fn(&[u8]) -> bool) -> bool {
    f(s.as_bytes()) || (s.ends_with('\n') && f(&s.as_bytes()[..s.len() - 1]))
}
fn digits(b: &[u8]) -> bool {
    b.iter().all(|c| c.is_ascii_digit())
}
fn p_number(b: &[u8]) -> bool {
    let b = b.strip_prefix(b"-").unwrap_or(b);
    let (int, frac) = match b.iter().position(|&c| c == b'.') {
        Some(p) => (&b[..p], Some(&b[p + 1..])),
        None => (b, None),
    };
    let int_ok = int == b"0" || (!int.is_empty() && int[0] != b'0' && digits(int));
    let frac_ok = match frac {
        None => true,
        Some(f) => !f.is_empty() && digits(f) && f[f.len() - 1] != b'0',
    };
    int_ok && frac_ok
}
fn p_integer(b: &[u8]) -> bool {
    let b = b.strip_prefix(b"-").unwrap_or(b);
    !b.is_empty() && b[0] != b'0' && digits(b)
}
fn p_date(b: &[u8]) -> bool {
    b.len() == 10 && digits(&b[0..4]) && b[4] == b'-' && digits(&b[5..7]) && b[7] == b'-' && digits(&b[8..10])
}
fn p_offset(b: &[u8]) -> bool {
    b.len() == 6 && (b[0] == b'+' || b[0] == b'-') && digits(&b[1..3]) && b[3] == b':' && digits(&b[4..6])
}
fn p_instant(b: &[u8]) -> bool {
    b.len() == 25
        && p_date(&b[0..10])
        && b[10] == b'T'
        && digits(&b[11..13])
        && b[13] == b':'
        && digits(&b[14..16])
        && b[16] == b':'
        && digits(&b[17..19])
        && p_offset(&b[19..25])
}
fn p_module(b: &[u8]) -> bool {
    let ok = |s: &[u8]| !s.is_empty() && s.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-');
    match b.iter().position(|&c| c == b'/') {
        Some(p) => ok(&b[..p]) && ok(&b[p + 1..]),
        None => false,
    }
}
fn p_key(b: &[u8]) -> bool {
    !b.is_empty() && b.iter().all(|&c| (0x21..=0x7e).contains(&c))
}
fn p_upper(b: &[u8]) -> bool {
    !b.is_empty() && b[0].is_ascii_uppercase() && b.iter().all(|c| c.is_ascii_alphanumeric())
}
fn p_code(b: &[u8]) -> bool {
    !b.is_empty() && b.iter().all(|c| c.is_ascii_alphanumeric())
}
fn p_label(b: &[u8]) -> bool {
    !b.is_empty() && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

#[derive(Clone, Copy)]
enum Pat {
    Number,
    Integer,
    Date,
    Instant,
    Offset,
    Module,
    Label,
    Upper,
    Code,
}
fn matches(p: Pat, s: &str) -> bool {
    match p {
        Pat::Number => py_full(s, p_number),
        Pat::Integer => py_full(s, p_integer),
        Pat::Date => py_full(s, p_date),
        Pat::Instant => py_full(s, p_instant),
        Pat::Offset => py_full(s, p_offset),
        Pat::Module => py_full(s, p_module),
        Pat::Label => py_full(s, p_label),
        Pat::Upper => py_full(s, p_upper),
        Pat::Code => py_full(s, p_code),
    }
}
/// Matched whole, as Python's `fullmatch`: no final newline allowed.
fn exact(p: Pat, s: &str) -> bool {
    let b = s.as_bytes();
    match p {
        Pat::Upper => p_upper(b),
        Pat::Label => p_label(b),
        Pat::Code => p_code(b),
        _ => matches(p, s) && !s.ends_with('\n'),
    }
}

fn key_ok(k: &str) -> bool {
    py_full(k, p_key)
}

/// Python's `str()` of a value, for the checks of a name written twice.
fn py_str(x: &J) -> String {
    match x {
        J::Str(s, _) => s.clone(),
        J::Bool(true) => "True".into(),
        J::Bool(false) => "False".into(),
        J::Null => "None".into(),
        other => format!("\u{1}{}", serde_like(other)),
    }
}
fn serde_like(x: &J) -> String {
    // Insertion order kept: Python's repr of a dict keeps it too.
    match x {
        J::Obj(p) => format!("{{{}}}", p.iter().map(|(k, v)| format!("{k:?}:{}", serde_like(v))).collect::<Vec<_>>().join(",")),
        J::Arr(a) => format!("[{}]", a.iter().map(serde_like).collect::<Vec<_>>().join(",")),
        J::Str(s, _) => format!("{s:?}"),
        other => canonical(other),
    }
}

fn is_in(x: &J, allowed: &[&str]) -> bool {
    matches!(x, J::Str(s, _) if allowed.contains(&s.as_str()))
}

impl C {
    pub fn new() -> C {
        C { problems: Vec::new(), in_read_rule: false, in_may_see: false }
    }
    fn bad(&mut self, path: &str) {
        self.problems.push(path.to_string());
    }
    fn text(&mut self, path: &str, x: &J) {
        self.text_p(path, x, None)
    }
    fn text_p(&mut self, path: &str, x: &J, pattern: Option<Pat>) {
        let (s, lone) = match x {
            J::Str(s, lone) => (s, *lone),
            _ => return self.bad(path),
        };
        if s.nfc().collect::<String>() != *s {
            self.bad(path);
        }
        if lone {
            self.bad(path);
        }
        if let Some(p) = pattern {
            if !matches(p, s) {
                self.bad(path);
            }
        }
    }
    fn number(&mut self, path: &str, x: &J) {
        self.text_p(path, x, Some(Pat::Number));
        if x.as_str() == Some("-0") {
            self.bad(path);
        }
    }
    fn boolean(&mut self, path: &str, x: &J) {
        if !matches!(x, J::Bool(_)) {
            self.bad(path);
        }
    }
    fn flag(&mut self, path: &str, x: &J) {
        if !x.is_true() {
            self.bad(path);
        }
    }
    fn one_of(&mut self, path: &str, x: &J, allowed: &[&str]) {
        if !is_in(x, allowed) {
            self.bad(path);
        }
    }
    fn time(&mut self, path: &str, x: &J) {
        match x {
            J::Str(s, _) if matches(Pat::Date, s) || matches(Pat::Instant, s) => {}
            _ => self.bad(path),
        }
    }
    fn obj(&mut self, path: &str, x: &J, parts: &[(&str, F)], required: &[&str]) -> bool {
        let pairs = match x {
            J::Obj(p) => p,
            _ => {
                self.bad(path);
                return false;
            }
        };
        for (k, v) in pairs {
            if !key_ok(k) {
                self.bad(path);
            }
            match parts.iter().find(|(name, _)| *name == k.as_str()) {
                None if crate::json::fault(3) => {}
                None => self.bad(path),
                Some((_, f)) => f(self, &format!("{path}.{k}"), v),
            }
        }
        for k in required {
            if !x.has(k) {
                self.bad(path);
            }
        }
        true
    }
    fn map(&mut self, path: &str, x: &J, value: F, key: Option<Pat>) {
        let pairs = match x {
            J::Obj(p) => p,
            _ => return self.bad(path),
        };
        for (k, v) in pairs {
            if !key_ok(k) {
                self.bad(path);
            } else if let Some(p) = key {
                if !matches(p, k) {
                    self.bad(path);
                }
            }
            value(self, &format!("{path}.{k}"), v);
        }
    }
    fn many(&mut self, path: &str, x: &J, member: F) {
        let a = match x {
            J::Arr(a) => a,
            _ => return self.bad(path),
        };
        for (i, v) in a.iter().enumerate() {
            member(self, &format!("{path}[{i}]"), v);
        }
    }

    // Values

    fn powers(&mut self, path: &str, x: &J) {
        self.map(path, x, &|c, p, v| c.text_p(p, v, Some(Pat::Integer)), None)
    }

    fn value_n(&mut self, path: &str, x: &J, in_example: bool, names: &[&str]) {
        let pairs = match x {
            J::Obj(p) if !p.is_empty() => p,
            _ => return self.bad(path),
        };
        let names: &[&str] = if in_example { &["choice", "entity", "concept"] } else { names };
        let fixed = ["number", "percent", "text", "yes_no", "date", "instant"];
        let kind: Vec<&String> = pairs.iter().map(|(k, _)| k).filter(|k| fixed.contains(&k.as_str()) || names.contains(&k.as_str())).collect();
        if kind.len() != 1 {
            return self.bad(path);
        }
        let k = kind[0].as_str();
        match k {
            "number" => self.obj(path, x, &[("number", &|c, p, v| c.number(p, v)), ("unit", &|c, p, v| c.powers(p, v))], &[]),
            "percent" => self.obj(path, x, &[("percent", &|c, p, v| c.number(p, v))], &[]),
            "text" => self.obj(path, x, &[("text", &|c, p, v| c.text(p, v)), ("lang", &|c, p, v| c.text(p, v))], &[]),
            "yes_no" => self.obj(path, x, &[("yes_no", &|c, p, v| c.boolean(p, v))], &[]),
            "date" => self.obj(path, x, &[("date", &|c, p, v| c.text_p(p, v, Some(Pat::Date)))], &[]),
            "instant" => self.obj(path, x, &[("instant", &|c, p, v| c.text_p(p, v, Some(Pat::Instant)))], &[]),
            name => {
                let checker: F = &|c, p, v| c.text(p, v);
                self.obj(path, x, &[(name, checker)], &[])
            }
        };
    }
    fn value(&mut self, path: &str, x: &J) {
        self.value_n(path, x, false, &[])
    }
    fn example_value(&mut self, path: &str, x: &J) {
        self.value_n(path, x, true, &[])
    }

    fn value_type(&mut self, path: &str, x: &J, intermediate: bool) {
        let mut allowed: Vec<&str> = VALUE_TYPES.to_vec();
        if intermediate {
            allowed.extend(INTERMEDIATE_TYPES);
        }
        let allowed_ref = &allowed;
        self.obj(
            path,
            x,
            &[
                ("type", &|c, p, v| c.one_of(p, v, allowed_ref)),
                ("to", &|c, p, v| c.text(p, v)),
                ("quantity", &|c, p, v| c.powers(p, v)),
                ("direction", &|c, p, v| c.one_of(p, v, &DIRECTIONS)),
                ("many", &|c, p, v| c.flag(p, v)),
            ],
            &["type"],
        );
    }

    // Formulas

    pub fn node(&mut self, path: &str, x: &J) {
        let op = match x.get("op") {
            Some(J::Str(s, _)) if x.is_obj() => s.clone(),
            _ => return self.bad(path),
        };
        let n: F = &|c, p, v| c.node(p, v);
        let t: F = &|c, p, v| c.text(p, v);
        let skip: F = &|_, _, _| {};
        let many_n: F = &|c, p, v| c.many(p, v, &|c, q, w| c.node(q, w));
        let mut parts: Vec<(&str, F)> = Vec::new();
        let o = op.as_str();
        if o == "value" {
            parts.push(("value", &|c, p, v| c.value(p, v)));
            if let Some(v @ J::Obj(_)) = x.get("value") {
                let s = match v.get("number").or_else(|| v.get("percent")) {
                    Some(J::Str(s, _)) => s.starts_with('-'),
                    _ => false,
                };
                if s {
                    self.bad(path);
                }
            }
        } else if o == "name" {
            parts.push(("name", t));
        } else if ["this", "T", "this_action", "contributions"].contains(&o) {
        } else if READ_VALUES.contains(&o) {
            if o == "reader" && self.in_may_see {
                self.bad(path);
            } else if !(self.in_read_rule || self.in_may_see) {
                self.bad(path);
            }
        } else if WORKFLOW_VALUES.contains(&o) {
            if !self.in_may_see {
                self.bad(path);
            }
        } else if o == "get" {
            parts.extend([("from", n), ("name", t), ("args", many_n)]);
        } else if o == "call" {
            self.written_limits(path, x);
            let names: Vec<&str> = CORE_OPERATIONS.iter().chain(EXTENSION_NAMES.iter()).copied().collect();
            let names_ref = &names;
            let name_check: F = &|c, p, v| c.one_of(p, v, names_ref);
            let args: F = &|c, p, v| c.many(p, v, &|c, q, w| c.argument(q, w));
            let named: F = &|c, p, v| {
                let list: Vec<(&str, F)> = NAMED_ARGUMENTS
                    .iter()
                    .chain(EXTENSION_ARGUMENTS.iter())
                    .map(|&k| -> (&str, F) { (k, &|c: &mut C, q: &str, w: &J| c.argument(q, w)) })
                    .collect();
                c.obj(p, v, &list, &[]);
            };
            return self.finish_node(path, x, &op, vec![("name", name_check), ("args", args), ("named", named)]);
        } else if o == "helper" {
            parts.extend([("name", t), ("args", many_n)]);
        } else if o == "negate" || o == "not" {
            parts.push(("x", n));
        } else if BINARY.contains(&o) {
            parts.extend([("a", n), ("b", n)]);
        } else if o == "if" {
            parts.extend([("condition", n), ("then", n), ("else", n)]);
        } else if o == "with" {
            parts.extend([("record", n), ("name", t), ("value", n)]);
        } else if o == "let" {
            parts.extend([("name", t), ("value", n), ("body", n)]);
        } else if o == "record" {
            parts.push(("parts", &|c, p, v| {
                c.many(p, v, &|c, q, w| {
                    c.obj(q, w, &[("name", &|c, r, s| c.text(r, s)), ("value", &|c, r, s| c.node(r, s))], &["name", "value"]);
                })
            }));
        } else if o == "list" {
            parts.push(("members", many_n));
        } else {
            return self.bad(path);
        }
        let _ = skip;
        self.finish_node(path, x, &op, parts)
    }

    fn finish_node(&mut self, path: &str, x: &J, op: &str, parts: Vec<(&str, F)>) {
        let required: Vec<&str> = parts.iter().map(|(k, _)| *k).filter(|k| !(op == "get" && *k == "args") && *k != "named").collect();
        let skip: F = &|_, _, _| {};
        let mut all: Vec<(&str, F)> = vec![("op", skip)];
        all.extend(parts);
        self.obj(path, x, &all, &required);
    }

    fn written_limits(&mut self, path: &str, x: &J) {
        let empty = J::Obj(vec![]);
        let named = match x.get("named") {
            Some(n @ J::Obj(_)) => n,
            _ => &empty,
        };
        let fixed = |key: &str, kind: &str| -> Option<J> {
            let node = named.get(key)?;
            if !node.is_obj() || node.get("op").and_then(|o| o.as_str()) != Some("value") {
                return None;
            }
            let v = node.get("value")?;
            if !v.is_obj() {
                return None;
            }
            v.get(kind).cloned()
        };
        let name = x.get("name").and_then(|n| n.as_str());
        if name == Some("iterate") && named.has("limit") {
            let ok = match fixed("limit", "number") {
                Some(J::Str(l, _)) => {
                    matches(Pat::Integer, &l)
                        && !l.starts_with('-')
                        && !named.get("limit").and_then(|n| n.get("value")).map(|v| v.has("unit")).unwrap_or(false)
                }
                _ => false,
            };
            if !ok {
                self.bad(path);
            }
        }
        if name.and_then(extension_of) == Some("functions") && named.has("to") {
            match fixed("to", "number") {
                Some(J::Str(s, _)) if s != "0" => {}
                _ => self.bad(path),
            }
        }
        if named.has("descending") && !matches!(fixed("descending", "yes_no"), Some(J::Bool(true))) {
            self.bad(path);
        }
    }

    fn argument(&mut self, path: &str, x: &J) {
        if x.is_obj() && x.has("bind") {
            self.obj(
                path,
                x,
                &[("bind", &|c, p, v| c.many(p, v, &|c, q, w| c.text(q, w))), ("body", &|c, p, v| c.node(p, v))],
                &["bind", "body"],
            );
        } else if x.is_obj() && x.has("unit") {
            self.obj(path, x, &[("unit", &|c, p, v| c.powers(p, v))], &[]);
        } else {
            self.node(path, x);
        }
    }

    // Cards

    fn card_parts<'a>() -> Vec<(&'a str, F<'a>)> {
        vec![
            ("form", &|_: &mut C, _: &str, _: &J| {}),
            ("label", &|c: &mut C, p: &str, v: &J| c.map(p, v, &|c, q, w| c.text(q, w), None)),
            ("definition", &|c: &mut C, p: &str, v: &J| c.map(p, v, &|c, q, w| c.text(q, w), None)),
            ("includes", &|c: &mut C, p: &str, v: &J| c.map(p, v, &|c, q, w| c.many(q, w, &|c, r, s| c.text(r, s)), None)),
            ("excludes", &|c: &mut C, p: &str, v: &J| c.map(p, v, &|c, q, w| c.many(q, w, &|c, r, s| c.text(r, s)), None)),
            ("note", &|c: &mut C, p: &str, v: &J| c.map(p, v, &|c, q, w| c.many(q, w, &|c, r, s| c.text(r, s)), None)),
            ("bridges", &|c: &mut C, p: &str, v: &J| {
                c.many(p, v, &|c, q, w| {
                    c.obj(q, w, &[("relation", &|c, r, s| c.one_of(r, s, &BRIDGES)), ("target", &|c, r, s| c.text(r, s))], &["relation", "target"]);
                })
            }),
        ]
    }

    fn card(&mut self, path: &str, x: &J) {
        let form = match x.get("form") {
            Some(J::Str(f, _)) if x.is_obj() && FORMS.contains(&f.as_str()) => f.clone(),
            _ => return self.bad(path),
        };
        match form.as_str() {
            "example" => return self.example(path, x),
            "action_kind" => return self.action_kind(path, x),
            "reaction" => return self.reaction(path, x),
            "outgoing_mapping" => return self.outgoing_mapping(path, x),
            "incoming_mapping" => return self.incoming_mapping(path, x),
            "read_rule" => return self.read_rule(path, x),
            "agent_workflow" => return self.agent_workflow(path, x),
            _ => {}
        }
        let t: F = &|c, p, v| c.text(p, v);
        let mut parts = C::card_parts();
        match form.as_str() {
            "concept" => parts.push(("parent", t)),
            "property" => {
                parts.push(("type", &|c, p, v| c.value_type(p, v, false)));
                parts.push(("personal", &|c, p, v| c.boolean(p, v)));
                parts.push(("setting", &|c, p, v| c.flag(p, v)));
                parts.push(("default", &|c, p, v| c.value_n(p, v, false, &["choice"])));
            }
            "choice_list" => {
                parts.push(("kind", &|c, p, v| c.one_of(p, v, &["open", "closed", "code"])));
                parts.push(("choices", &|c, p, v| c.many(p, v, &|c, q, w| c.text(q, w))));
                parts.push(("ordered", &|c, p, v| c.flag(p, v)));
                if x.has("ordered") {
                    let kind = x.get("kind");
                    let closed = match kind {
                        None => true,
                        Some(k) => k.as_str() == Some("closed"),
                    };
                    if !closed {
                        self.bad(path);
                    }
                }
            }
            "choice" => parts.push(("list", t)),
            _ => {
                parts.push(("formula", &|c, p, v| c.node(p, v)));
                parts.push(("personal", &|c, p, v| c.boolean(p, v)));
                if form == "computed" || form == "helper" {
                    parts.push(("concept", t));
                    parts.push(("parameters", &|c, p, v| c.many(p, v, &|c, q, w| c.text(q, w))));
                    if form == "helper" {
                        parts.push(("result", &|c, p, v| c.value_type(p, v, true)));
                    } else {
                        parts.push(("result", &|c, p, v| c.value_type(p, v, false)));
                    }
                }
                if form == "computed" {
                    parts.push(("open", &|c, p, v| c.boolean(p, v)));
                }
                if form == "constraint" {
                    parts.push(("concept", t));
                    parts.push(("message", &|c, p, v| c.map(p, v, &|c, q, w| c.text(q, w), None)));
                }
                if form == "contribution" {
                    parts.push(("to", &|c, p, v| {
                        c.obj(p, v, &[("concept", &|c, q, w| c.text(q, w)), ("property", &|c, q, w| c.text(q, w))], &["concept", "property"]);
                    }));
                }
            }
        }
        self.obj(path, x, &parts, &[]);
    }

    fn action_kind(&mut self, path: &str, x: &J) {
        let t: F = &|c, p, v| c.text(p, v);
        let mode: F = &|c, p, v| c.one_of(p, v, &MODES);
        let mut parts = C::card_parts();
        parts.push(("reason_required", &|c, p, v| c.flag(p, v)));
        parts.push(("as_written", &|c, p, v| c.flag(p, v)));
        parts.push(("entities", &|c, p, v| {
            c.map(
                p,
                v,
                &|c, q, w| {
                    c.obj(
                        q,
                        w,
                        &[
                            ("concept", &|c, r, s| c.text(r, s)),
                            ("which_concept", &|c, r, s| c.one_of(r, s, &["any"])),
                            ("narrower", &|c, r, s| c.flag(r, s)),
                            ("is", &|c, r, s| c.one_of(r, s, &ENTITY_STATES)),
                            ("repeats", &|c, r, s| c.flag(r, s)),
                            ("within", &|c, r, s| c.text(r, s)),
                        ],
                        &[],
                    );
                },
                Some(Pat::Label),
            )
        }));
        parts.push(("given", &|c, p, v| {
            c.map(
                p,
                v,
                &|c, q, w| {
                    c.obj(
                        q,
                        w,
                        &[
                            ("entity", &|c, r, s| c.text(r, s)),
                            ("property", &|c, r, s| c.text(r, s)),
                            ("which_property", &|c, r, s| c.one_of(r, s, &WHICH_PROPERTY)),
                            ("required", &|c, r, s| c.flag(r, s)),
                            ("many", &|c, r, s| c.flag(r, s)),
                            ("mode", &|c, r, s| c.one_of(r, s, &MODES)),
                        ],
                        &[],
                    );
                },
                Some(Pat::Label),
            )
        }));
        parts.push(("fixed", &|c, p, v| {
            c.map(
                p,
                v,
                &|c, q, w| {
                    c.map(
                        q,
                        w,
                        &|c, r, s| {
                            c.obj(r, s, &[("value", &|c, a, b| c.fixed_value(a, b)), ("mode", &|c, a, b| c.one_of(a, b, &MODES))], &[]);
                        },
                        None,
                    )
                },
                None,
            )
        }));
        let _ = (t, mode);
        if !self.obj(path, x, &parts, &[]) {
            return;
        }
        if x.has("as_written") {
            for part in ["entities", "given", "fixed"] {
                if x.has(part) {
                    self.bad(path);
                }
            }
        }
        if let Some(J::Obj(entities)) = x.get("entities") {
            for (name, e) in entities {
                if !e.is_obj() {
                    continue;
                }
                let p = format!("{path}.entities.{name}");
                if e.has("within") && !e.has("repeats") {
                    self.bad(&p);
                }
                if e.has("concept") && e.has("which_concept") {
                    self.bad(&p);
                }
                if is_in(e.get("is").unwrap_or(&J::Null), &["new", "existing_or_new"]) && e.has("which_concept") {
                    self.bad(&p);
                }
                if e.has("narrower") && (e.get("is").and_then(|i| i.as_str()) == Some("existing") || e.has("which_concept")) {
                    self.bad(&p);
                }
            }
        }
        if let Some(J::Obj(given)) = x.get("given") {
            for (name, g) in given {
                if g.is_obj() && g.has("property") && g.has("which_property") {
                    self.bad(&format!("{path}.given.{name}"));
                }
            }
        }
    }

    fn written_amount(&mut self, path: &str, x: &J) {
        self.value(path, x);
        if x.is_obj() {
            let ok = match (x.get("number"), x.get("unit")) {
                (Some(J::Str(n, _)), Some(J::Obj(u))) => matches(Pat::Number, n) && !n.starts_with('-') && n != "0" && !u.is_empty(),
                _ => false,
            };
            if !ok {
                self.bad(path);
            }
        }
    }

    fn reaction(&mut self, path: &str, x: &J) {
        let formulas: F = &|c, p, v| c.map(p, v, &|c, q, w| c.node(q, w), Some(Pat::Label));
        let mut parts = C::card_parts();
        parts.push(("concept", &|c, p, v| c.text(p, v)));
        parts.push(("condition", &|c, p, v| c.node(p, v)));
        parts.push(("consequence", &|c, p, v| {
            let formulas: F = &|c, p, v| c.map(p, v, &|c, q, w| c.node(q, w), Some(Pat::Label));
            c.obj(
                p,
                v,
                &[
                    ("action_kind", &|c, q, w| c.text(q, w)),
                    ("mapping", &|c, q, w| c.text(q, w)),
                    ("workflow", &|c, q, w| c.text(q, w)),
                    ("entities", formulas),
                    ("given", formulas),
                ],
                &[],
            );
        }));
        parts.push(("once_per", &|c, p, v| {
            c.obj(p, v, &[("period", &|c, q, w| c.written_amount(q, w))], &["period"]);
        }));
        parts.push(("late", &|c, p, v| c.one_of(p, v, &LATE)));
        parts.push(("gather", &|c, p, v| {
            c.obj(p, v, &[("window", &|c, q, w| c.written_amount(q, w)), ("key", &|c, q, w| c.node(q, w))], &["window", "key"]);
        }));
        let _ = formulas;
        if !self.obj(path, x, &parts, &[]) {
            return;
        }
        let empty = J::Obj(vec![]);
        let consequence = match x.get("consequence") {
            Some(c @ J::Obj(_)) => c,
            _ => &empty,
        };
        let named: Vec<&str> = CONSEQUENCES.iter().copied().filter(|k| consequence.has(k)).collect();
        if x.has("consequence") && named.len() != 1 {
            self.bad(&format!("{path}.consequence"));
        }
        if !consequence.has("action_kind") {
            for part in ["entities", "given"] {
                if consequence.has(part) {
                    self.bad(&format!("{path}.consequence"));
                }
            }
        }
        if x.has("gather") && x.has("consequence") && named != ["workflow"] {
            self.bad(path);
        }
    }

    // Mappings

    fn path_of_field(&mut self, path: &str, x: &J) {
        self.many(path, x, &|c, p, v| c.text(p, v));
        if matches!(x, J::Arr(a) if a.is_empty()) {
            self.bad(path);
        }
    }

    fn sendable(&mut self, path: &str, x: &J) {
        self.value(path, x);
        if x.is_obj() && x.has("unit") {
            self.bad(path);
        }
        if x.is_obj() && x.has("percent") {
            self.bad(path);
        }
    }

    fn field_out(&mut self, path: &str, x: &J) {
        self.obj(
            path,
            x,
            &[
                ("property", &|c, p, v| c.text(p, v)),
                ("value", &|c, p, v| c.sendable(p, v)),
                ("each", &|c, p, v| c.text(p, v)),
                ("fields", &|c, p, v| c.map(p, v, &|c, q, w| c.field_out(q, w), None)),
            ],
            &[],
        );
        if !x.is_obj() {
            return;
        }
        if ["property", "value", "fields"].iter().filter(|k| x.has(k)).count() > 1 {
            self.bad(path);
        }
        if x.has("each") && !x.has("fields") {
            self.bad(path);
        }
    }

    fn outgoing_mapping(&mut self, path: &str, x: &J) {
        let mut parts = C::card_parts();
        parts.push(("concept", &|c, p, v| c.text(p, v)));
        parts.push(("channel", &|c, p, v| c.one_of(p, v, &CHANNELS)));
        parts.push(("destination", &|c, p, v| {
            c.obj(
                p,
                v,
                &[
                    ("recipient", &|c, q, w| c.text(q, w)),
                    ("system", &|c, q, w| c.text(q, w)),
                    ("address", &|c, q, w| c.text(q, w)),
                    ("secret", &|c, q, w| c.text(q, w)),
                ],
                &[],
            );
        }));
        parts.push(("fields", &|c, p, v| c.map(p, v, &|c, q, w| c.field_out(q, w), None)));
        parts.push(("answer", &|c, p, v| c.text(p, v)));
        if !self.obj(path, x, &parts, &[]) {
            return;
        }
        if let Some(d @ J::Obj(_)) = x.get("destination") {
            if d.has("recipient") && d.has("system") {
                self.bad(&format!("{path}.destination"));
            }
        }
    }

    fn change(&mut self, path: &str, x: &J, extra: &[(&str, F)]) {
        let codes: F = &|c, p, v| {
            c.many(p, v, &|c, q, w| {
                c.obj(q, w, &[("code", &|c, r, s| c.text(r, s)), ("choice", &|c, r, s| c.text(r, s))], &["code", "choice"]);
            });
            if let J::Arr(a) = v {
                let seen: Vec<String> = a.iter().filter(|w| w.is_obj()).map(|w| py_str(w.get("code").unwrap_or(&J::Null))).collect();
                let set: BTreeSet<&String> = seen.iter().collect();
                if seen.len() != set.len() {
                    c.bad(p);
                }
            }
        };
        let scale: F = &|c, p, v| {
            c.number(p, v);
            if matches!(v.as_str(), Some("0" | "1")) {
                c.bad(p);
            }
        };
        let mut parts: Vec<(&str, F)> = vec![
            ("field", &|c, p, v| c.path_of_field(p, v)),
            ("codes", codes),
            ("otherwise", &|c, p, v| c.text(p, v)),
            ("scale", scale),
            ("unit", &|c, p, v| c.powers(p, v)),
            ("time", &|c, p, v| c.one_of(p, v, &TIME_FORMATS)),
            ("find", &|c, p, v| c.text(p, v)),
        ];
        for (k, f) in extra {
            if let Some(slot) = parts.iter_mut().find(|(n, _)| n == k) {
                slot.1 = *f;
            } else {
                parts.push((k, *f));
            }
        }
        if !self.obj(path, x, &parts, &[]) {
            return;
        }
        let groups: [&[&str]; 4] = [&["codes", "otherwise"], &["scale", "unit"], &["time"], &["find"]];
        if groups.iter().filter(|g| g.iter().any(|k| x.has(k))).count() > 1 {
            self.bad(path);
        }
        if x.has("otherwise") && !x.has("codes") {
            self.bad(path);
        }
    }

    fn part_in(&mut self, path: &str, x: &J) {
        self.change(
            path,
            x,
            &[("value", &|c, p, v| c.value_n(p, v, false, &["choice"])), ("when_new", &|c, p, v| c.flag(p, v))],
        );
        if let J::Obj(pairs) = x {
            if x.has("field") && x.has("value") {
                self.bad(path);
            }
            if x.has("value") && pairs.iter().any(|(k, _)| k != "value" && k != "when_new") {
                self.bad(path);
            }
        }
    }

    fn entity_in(&mut self, path: &str, x: &J) {
        self.obj(
            path,
            x,
            &[
                ("field", &|c, p, v| c.path_of_field(p, v)),
                ("find", &|c, p, v| c.text(p, v)),
                ("find_or_create", &|c, p, v| c.text(p, v)),
                ("about", &|c, p, v| c.flag(p, v)),
                ("each", &|c, p, v| c.path_of_field(p, v)),
            ],
            &[],
        );
        let pairs = match x {
            J::Obj(p) => p,
            _ => return,
        };
        let ways = ["find", "find_or_create", "about"].iter().filter(|k| x.has(k)).count();
        if ways > 1 {
            self.bad(path);
        }
        if (x.has("find") || x.has("find_or_create")) && !x.has("field") {
            self.bad(path);
        }
        if x.has("field") && !(x.has("find") || x.has("find_or_create")) {
            self.bad(path);
        }
        if x.has("about") && pairs.len() > 1 {
            self.bad(path);
        }
    }

    fn incoming_mapping(&mut self, path: &str, x: &J) {
        let mut parts = C::card_parts();
        parts.push(("sender", &|c, p, v| c.text(p, v)));
        parts.push(("match", &|c, p, v| {
            c.many(p, v, &|c, q, w| {
                c.obj(q, w, &[("field", &|c, r, s| c.path_of_field(r, s)), ("equals", &|c, r, s| c.text(r, s))], &["field", "equals"]);
            })
        }));
        parts.push(("number", &|c, p, v| c.path_of_field(p, v)));
        parts.push(("valid", &|c, p, v| {
            c.obj(p, v, &[("field", &|c, q, w| c.path_of_field(q, w)), ("time", &|c, q, w| c.one_of(q, w, &TIME_FORMATS))], &["field", "time"]);
        }));
        parts.push(("action_kind", &|c, p, v| c.text(p, v)));
        parts.push(("entities", &|c, p, v| c.map(p, v, &|c, q, w| c.entity_in(q, w), Some(Pat::Label))));
        parts.push(("given", &|c, p, v| c.map(p, v, &|c, q, w| c.part_in(q, w), Some(Pat::Label))));
        self.obj(path, x, &parts, &[]);
    }

    // Read rules

    fn read_rule(&mut self, path: &str, x: &J) {
        let mut parts = C::card_parts();
        parts.push(("applies_to", &|c, p, v| {
            c.obj(
                p,
                v,
                &[("concept", &|c, q, w| c.text(q, w)), ("properties", &|c, q, w| {
                    c.many(q, w, &|c, r, s| c.text(r, s));
                    if let J::Arr(a) = w {
                        if a.is_empty() {
                            c.bad(q);
                        }
                        let set: BTreeSet<String> = a.iter().map(py_str).collect();
                        if set.len() != a.len() {
                            c.bad(q);
                        }
                    }
                })],
                &[],
            );
        }));
        parts.push(("closes", &|c, p, v| c.flag(p, v)));
        parts.push(("condition", &|c, p, v| {
            c.in_read_rule = true;
            c.node(p, v);
            c.in_read_rule = false;
        }));
        self.obj(path, x, &parts, &[]);
    }

    // Agent workflows

    fn names(&mut self, path: &str, x: &J) {
        self.many(path, x, &|c, p, v| c.text(p, v));
        if let J::Arr(a) = x {
            if a.is_empty() {
                self.bad(path);
            }
            let set: BTreeSet<String> = a.iter().map(py_str).collect();
            if set.len() != a.len() {
                self.bad(path);
            }
        }
    }

    fn agent_workflow(&mut self, path: &str, x: &J) {
        let entry: F = &|c, p, v| {
            c.obj(
                p,
                v,
                &[
                    ("applies_to", &|c, q, w| {
                        c.obj(q, w, &[("concept", &|c, r, s| c.text(r, s)), ("properties", &|c, r, s| c.names(r, s))], &[]);
                    }),
                    ("condition", &|c, q, w| {
                        c.in_may_see = true;
                        c.node(q, w);
                        c.in_may_see = false;
                    }),
                ],
                &[],
            );
        };
        let kind: F = &|c, p, v| {
            c.obj(p, v, &[("direct", &|c, q, w| c.flag(q, w)), ("settings", &|c, q, w| c.names(q, w))], &[]);
        };
        let limits: F = &|c, p, v| {
            c.obj(
                p,
                v,
                &[
                    ("value_of", &|c, q, w| {
                        c.map(
                            q,
                            w,
                            &|c, r, s| {
                                c.obj(r, s, &[("entity", &|c, a, b| c.text(a, b)), ("property", &|c, a, b| c.text(a, b))], &["entity", "property"]);
                            },
                            Some(Pat::Label),
                        )
                    }),
                    ("value_per_action", &|c, q, w| c.text(q, w)),
                    ("total_per_task", &|c, q, w| c.text(q, w)),
                    ("actions_per_task", &|c, q, w| c.text(q, w)),
                    ("task_life", &|c, q, w| c.text(q, w)),
                    ("actions_per_period", &|c, q, w| {
                        c.obj(q, w, &[("window", &|c, r, s| c.one_of(r, s, &WINDOWS)), ("limit", &|c, r, s| c.text(r, s))], &["window", "limit"]);
                    }),
                    ("only_for", &|c, q, w| {
                        c.map(q, w, &|c, r, s| c.map(r, s, &|c, a, b| c.text(a, b), Some(Pat::Label)), Some(Pat::Label))
                    }),
                ],
                &[],
            );
        };
        let may_see: F = &|c, p, v| c.map(p, v, entry, Some(Pat::Label));
        let may_do: F = &|c, p, v| c.map(p, v, kind, Some(Pat::Label));
        let mut parts = C::card_parts();
        parts.push(("may_see", may_see));
        parts.push(("may_do", may_do));
        parts.push(("draft_operations", &|c, p, v| c.names(p, v)));
        parts.push(("limits", limits));
        parts.push(("used_by_people", &|c, p, v| c.flag(p, v)));
        parts.push(("responsible", &|c, p, v| c.text(p, v)));
        parts.push(("summary", &|c, p, v| c.text(p, v)));
        parts.push(("brief", &|c, p, v| c.map(p, v, &|c, q, w| c.text(q, w), None)));
        if !self.obj(path, x, &parts, &[]) {
            return;
        }
        let empty = J::Obj(vec![]);
        let lim = match x.get("limits") {
            Some(l @ J::Obj(_)) => l,
            _ => &empty,
        };
        let of_a_value = ["value_per_action", "total_per_task"].iter().any(|k| lim.has(k));
        if of_a_value && !lim.has("value_of") {
            self.bad(&format!("{path}.limits"));
        }
        if lim.has("value_of") && !of_a_value {
            self.bad(&format!("{path}.limits"));
        }
        let may_do = match x.get("may_do") {
            Some(m @ J::Obj(_)) => m,
            _ => &empty,
        };
        for part in ["value_of", "only_for"] {
            if let Some(J::Obj(names)) = lim.get(part) {
                for (name, _) in names {
                    if !may_do.has(name) {
                        self.bad(&format!("{path}.limits.{part}"));
                    }
                }
            }
        }
        let own = own_settings(x);
        if let J::Obj(kinds) = may_do {
            for (name, k) in kinds {
                if let Some(J::Arr(settings)) = k.get("settings") {
                    for s in settings {
                        if let J::Str(s, _) = s {
                            if own.contains(s) {
                                self.bad(&format!("{path}.may_do.{name}"));
                            }
                        }
                    }
                }
            }
        }
    }

    fn task(&mut self, path: &str, x: &J) {
        self.obj(
            path,
            x,
            &[
                ("workflow", &|c, p, v| c.text(p, v)),
                ("started", &|c, p, v| c.time(p, v)),
                ("subject", &|c, p, v| c.names(p, v)),
                ("key", &|c, p, v| c.example_value(p, v)),
                ("on_behalf_of", &|c, p, v| c.text(p, v)),
            ],
            &[],
        );
        if x.is_obj() && x.has("key") && !x.has("subject") {
            self.bad(path);
        }
    }

    fn attempt(&mut self, path: &str, x: &J) {
        let refused: F = &|c, p, v| {
            c.many(p, v, &|c, q, w| c.one_of(q, w, &REFUSALS));
            if let J::Arr(a) = v {
                if a.is_empty() {
                    c.bad(p);
                }
                let set: BTreeSet<String> = a.iter().map(py_str).collect();
                if set.len() != a.len() {
                    c.bad(p);
                }
            }
        };
        let result: F = &|c, p, v| {
            c.obj(p, v, &[("direct", &|c, q, w| c.flag(q, w)), ("proposal", &|c, q, w| c.flag(q, w)), ("refused", refused)], &[]);
            if let J::Obj(pairs) = v {
                if pairs.len() != 1 {
                    c.bad(p);
                }
            }
        };
        self.obj(
            path,
            x,
            &[
                ("task", &|c, p, v| c.text(p, v)),
                ("read_at", &|c, p, v| c.time(p, v)),
                ("question", &|c, p, v| c.sees_question(p, v)),
                ("call", &|c, p, v| c.call(p, v, Some(result))),
                ("propose", &|c, p, v| c.flag(p, v)),
            ],
            &[],
        );
        if !x.is_obj() {
            return;
        }
        if x.has("question") == x.has("call") {
            self.bad(path);
        }
        if x.has("read_at") && !x.has("question") {
            self.bad(path);
        }
        if x.has("propose") && !x.has("call") {
            self.bad(path);
        }
        if let Some(call @ J::Obj(_)) = x.get("call") {
            if let Some(r @ J::Obj(_)) = call.get("result") {
                if x.has("propose") && r.has("direct") {
                    self.bad(path);
                }
                if !x.has("propose") && r.has("proposal") {
                    self.bad(path);
                }
            }
        }
    }

    fn sees_question(&mut self, path: &str, x: &J) {
        let result: F = &|c, p, v| {
            c.obj(p, v, &[("visible", &|c, q, w| c.flag(q, w)), ("closed", &|c, q, w| c.flag(q, w))], &[]);
            if let J::Obj(pairs) = v {
                if pairs.len() != 1 {
                    c.bad(p);
                }
            }
        };
        self.obj(
            path,
            x,
            &[
                ("entity", &|c, p, v| c.text(p, v)),
                ("property", &|c, p, v| c.text(p, v)),
                ("T", &|c, p, v| c.time(p, v)),
                ("R", &|c, p, v| c.time(p, v)),
                ("result", result),
            ],
            &[],
        );
    }

    fn content_out(&mut self, path: &str, x: &J) {
        if let J::Arr(_) = x {
            return self.many(path, x, &|c, p, v| c.map(p, v, &|c, q, w| c.content_out(q, w), None));
        }
        if x.is_obj() && x.has("fields") {
            self.obj(path, x, &[("fields", &|c, p, v| c.map(p, v, &|c, q, w| c.content_out(q, w), None))], &[]);
            return;
        }
        self.sendable(path, x);
    }

    fn message_result(&mut self, path: &str, x: &J, kind: Option<&J>) {
        if kind.and_then(|k| k.as_str()) == Some("message_out") {
            let closed: F = &|c, p, v| {
                c.many(p, v, &|c, q, w| c.path_of_field(q, w));
                if let J::Arr(a) = v {
                    if a.is_empty() {
                        c.bad(p);
                    }
                    let set: BTreeSet<String> = a.iter().filter(|w| matches!(w, J::Arr(_))).map(canonical).collect();
                    if set.len() != a.len() {
                        c.bad(p);
                    }
                }
            };
            self.obj(
                path,
                x,
                &[
                    ("recipient", &|c, p, v| c.text(p, v)),
                    ("system", &|c, p, v| c.text(p, v)),
                    ("address", &|c, p, v| c.sendable(p, v)),
                    ("fields", &|c, p, v| c.map(p, v, &|c, q, w| c.content_out(q, w), None)),
                    ("closed", closed),
                ],
                &[],
            );
            if x.is_obj() && x.has("recipient") && x.has("system") {
                self.bad(path);
            }
            if x.is_obj() && x.has("closed") {
                for part in ["fields", "address"] {
                    if x.has(part) {
                        self.bad(path);
                    }
                }
            }
            return;
        }
        let given_value: F = &|c, p, v| {
            if let J::Arr(_) = v {
                c.many(p, v, &|c, q, w| c.example_value(q, w));
            } else {
                c.example_value(p, v);
            }
        };
        let one: F = &|c, p, v| {
            c.obj(
                p,
                v,
                &[
                    ("id", &|c, q, w| c.text_p(q, w, Some(Pat::Label))),
                    ("new", &|c, q, w| c.flag(q, w)),
                    ("within", &|c, q, w| c.text(q, w)),
                    ("given", &|c, q, w| c.map(q, w, given_value, Some(Pat::Label))),
                ],
                &["id"],
            );
        };
        self.obj(
            path,
            x,
            &[
                ("call", &|c, p, v| {
                    c.obj(
                        p,
                        v,
                        &[
                            ("mapping", &|c, q, w| c.text(q, w)),
                            ("number", &|c, q, w| c.text(q, w)),
                            ("action_kind", &|c, q, w| c.text(q, w)),
                            ("actor", &|c, q, w| c.text(q, w)),
                            ("valid", &|c, q, w| c.time(q, w)),
                            ("entities", &|c, q, w| c.map(q, w, &|c, r, s| c.many(r, s, one), Some(Pat::Label))),
                        ],
                        &[],
                    );
                }),
                ("rejected", &|c, p, v| c.one_of(p, v, &REJECTIONS)),
                ("rejected_by", &|c, p, v| c.text(p, v)),
                ("entity", &|c, p, v| c.text(p, v)),
                ("at", &|c, p, v| c.time(p, v)),
            ],
            &[],
        );
        if let J::Obj(pairs) = x {
            if x.has("call") == x.has("rejected") {
                self.bad(path);
            }
            if x.has("rejected") && pairs.len() > 1 {
                self.bad(path);
            }
        }
    }

    fn fixed_value(&mut self, path: &str, x: &J) {
        if x.is_obj() && x.has("call") {
            self.obj(path, x, &[("call", &|c, p, v| c.one_of(p, v, &CALL_VALUES))], &[]);
            return;
        }
        self.value_n(path, x, false, &["choice", "entity"]);
    }

    fn fact(&mut self, path: &str, x: &J) {
        self.obj(
            path,
            x,
            &[
                ("label", &|c, p, v| c.text_p(p, v, Some(Pat::Label))),
                ("entity", &|c, p, v| c.text(p, v)),
                ("property", &|c, p, v| c.text(p, v)),
                ("value", &|c, p, v| c.example_value(p, v)),
                ("valid", &|c, p, v| c.time(p, v)),
                ("recorded", &|c, p, v| c.time(p, v)),
                ("kind", &|c, p, v| c.one_of(p, v, &FACT_KINDS)),
                ("target", &|c, p, v| c.text(p, v)),
            ],
            &["label", "entity", "property"],
        );
    }

    fn result(&mut self, path: &str, x: &J, of_call: bool) {
        let kinds: &[&str] = if of_call { &["recorded", "rejected_by"] } else { &["value", "empty", "not_computable", "accepted", "rejected_by"] };
        if !x.is_obj() || kinds.iter().filter(|k| x.has(k)).count() != 1 {
            return self.bad(path);
        }
        let row: F = &|c, p, v| {
            c.obj(
                p,
                v,
                &[
                    ("entity", &|c, q, w| c.text(q, w)),
                    ("property", &|c, q, w| c.text(q, w)),
                    ("value", &|c, q, w| c.example_value(q, w)),
                    ("added", &|c, q, w| c.flag(q, w)),
                    ("ended", &|c, q, w| c.flag(q, w)),
                    ("corrected", &|c, q, w| c.flag(q, w)),
                    ("retracted", &|c, q, w| c.flag(q, w)),
                ],
                &["entity", "property"],
            );
            if v.is_obj() && ROW_MARKS.iter().filter(|m| v.has(m)).count() > 1 {
                c.bad(p);
            }
        };
        let rejected_by: F = &|c, p, v| c.text(p, v);
        let entity: F = &|c, p, v| c.text(p, v);
        let at: F = &|c, p, v| c.time(p, v);
        if of_call {
            self.obj(
                path,
                x,
                &[("recorded", &|c, p, v| c.many(p, v, row)), ("rejected_by", rejected_by), ("entity", entity), ("at", at)],
                &[],
            );
        } else {
            self.obj(
                path,
                x,
                &[
                    ("value", &|c, p, v| c.node(p, v)),
                    ("empty", &|c, p, v| c.flag(p, v)),
                    ("not_computable", &|c, p, v| c.text(p, v)),
                    ("accepted", &|c, p, v| c.flag(p, v)),
                    ("rejected_by", rejected_by),
                    ("entity", entity),
                    ("at", at),
                ],
                &[],
            );
        }
    }

    fn call(&mut self, path: &str, x: &J, result: Option<F>) {
        let given_value: F = &|c, p, v| {
            if v.is_obj() && v.has("property") {
                c.obj(p, v, &[("property", &|c, q, w| c.text(q, w)), ("value", &|c, q, w| c.example_value(q, w))], &["property"]);
            } else if let J::Arr(a) = v {
                c.many(p, v, &|c, q, w| c.example_value(q, w));
                let seen: Vec<String> = a.iter().filter(|w| w.is_obj()).map(canonical).collect();
                let set: BTreeSet<&String> = seen.iter().collect();
                if seen.len() != set.len() {
                    c.bad(p);
                }
            } else {
                c.example_value(p, v);
            }
        };
        let one: F = &|c, p, v| {
            c.obj(
                p,
                v,
                &[
                    ("id", &|c, q, w| c.text_p(q, w, Some(Pat::Label))),
                    ("new", &|c, q, w| c.flag(q, w)),
                    ("within", &|c, q, w| c.text(q, w)),
                    ("concept", &|c, q, w| c.text(q, w)),
                    ("given", &|c, q, w| c.map(q, w, given_value, Some(Pat::Label))),
                ],
                &["id"],
            );
        };
        let default_result: F = &|c, p, v| c.result(p, v, true);
        let result = result.unwrap_or(default_result);
        self.obj(
            path,
            x,
            &[
                ("action_kind", &|c, p, v| c.text(p, v)),
                ("recorded", &|c, p, v| c.time(p, v)),
                ("actor", &|c, p, v| c.text(p, v)),
                ("approver", &|c, p, v| c.text(p, v)),
                ("valid", &|c, p, v| c.time(p, v)),
                ("reason", &|c, p, v| c.text(p, v)),
                ("task", &|c, p, v| c.text(p, v)),
                ("on_behalf_of", &|c, p, v| c.text(p, v)),
                ("entities", &|c, p, v| c.map(p, v, &|c, q, w| c.many(q, w, one), Some(Pat::Label))),
                ("result", result),
            ],
            &[],
        );
    }

    fn step(&mut self, path: &str, x: &J) {
        let in_action = x.is_obj() && x.has("action");
        let member: F = &|c, p, v| {
            c.obj(p, v, &[("entity", &|c, q, w| c.text(q, w)), ("at", &|c, q, w| c.time(q, w)), ("late", &|c, q, w| c.flag(q, w))], &["entity"]);
        };
        let firing = move |c: &mut C, p: &str, v: &J| {
            c.obj(
                p,
                v,
                &[
                    ("reaction", &|c, q, w| c.text(q, w)),
                    ("entity", &|c, q, w| c.text(q, w)),
                    ("at", &|c, q, w| c.time(q, w)),
                    ("late", &|c, q, w| c.flag(q, w)),
                    ("entities", &|c, q, w| c.map(q, w, &|c, r, s| c.text(r, s), Some(Pat::Label))),
                    ("given", &|c, q, w| c.map(q, w, &|c, r, s| c.example_value(r, s), Some(Pat::Label))),
                    ("key", &|c, q, w| c.example_value(q, w)),
                    ("members", &|c, q, w| c.many(q, w, member)),
                ],
                &["reaction"],
            );
            if !v.is_obj() {
                return;
            }
            if v.has("entity") == v.has("members") {
                c.bad(p);
            }
            if v.has("members") {
                for part in ["at", "late", "entities", "given"] {
                    if v.has(part) {
                        c.bad(p);
                    }
                }
            } else if v.has("key") {
                c.bad(p);
            } else if v.has("late") && !in_action {
                c.bad(p);
            } else if in_action && v.has("at") && !v.has("late") {
                c.bad(p);
            }
        };
        let firing_ref: F = &firing;
        self.obj(
            path,
            x,
            &[
                ("clock", &|c, p, v| c.time(p, v)),
                ("action", &|c, p, v| {
                    c.obj(
                        p,
                        v,
                        &[
                            ("recorded", &|c, q, w| c.time(q, w)),
                            ("actor", &|c, q, w| c.text(q, w)),
                            ("approver", &|c, q, w| c.text(q, w)),
                            ("action_kind", &|c, q, w| c.text(q, w)),
                            ("reason", &|c, q, w| c.text(q, w)),
                            ("task", &|c, q, w| c.text(q, w)),
                            ("on_behalf_of", &|c, q, w| c.text(q, w)),
                            ("facts", &|c, q, w| c.many(q, w, &|c, r, s| c.fact(r, s))),
                        ],
                        &[],
                    );
                }),
                ("fires", &|c, p, v| c.many(p, v, firing_ref)),
            ],
            &[],
        );
        if x.is_obj() && x.has("clock") == x.has("action") {
            self.bad(path);
        }
    }

    fn example(&mut self, path: &str, x: &J) {
        let facts: F = &|c, p, v| c.many(p, v, &|c, q, w| c.fact(q, w));
        let kind = x.get("kind").cloned();
        let kind_ref = &kind;
        let questions: F = if kind.as_ref().and_then(|k| k.as_str()) == Some("sees") {
            &|c, p, v| c.many(p, v, &|c, q, w| c.sees_question(q, w))
        } else {
            &|c, p, v| {
                c.many(p, v, &|c, q, w| {
                    c.obj(
                        q,
                        w,
                        &[
                            ("entity", &|c, r, s| c.text(r, s)),
                            ("property", &|c, r, s| c.text(r, s)),
                            ("args", &|c, r, s| c.many(r, s, &|c, a, b| c.node(a, b))),
                            ("T", &|c, r, s| c.time(r, s)),
                            ("R", &|c, r, s| c.time(r, s)),
                            ("result", &|c, r, s| c.result(r, s, false)),
                        ],
                        &[],
                    );
                })
            }
        };
        self.obj(
            path,
            x,
            &[
                ("form", &|_, _, _| {}),
                ("kind", &|c, p, v| c.one_of(p, v, &EXAMPLE_KINDS)),
                ("title", &|c, p, v| c.text(p, v)),
                ("explanation", &|c, p, v| c.text(p, v)),
                ("domain", &|c, p, v| c.text(p, v)),
                ("zone", &|c, p, v| c.text_p(p, v, Some(Pat::Offset))),
                ("status", &|c, p, v| c.one_of(p, v, &["active", "replaced"])),
                ("reason", &|c, p, v| c.text(p, v)),
                ("replaced_by", &|c, p, v| c.text(p, v)),
                ("facts", &|c, p, v| {
                    c.obj(p, v, &[("as_in", &|c, q, w| c.text(q, w)), ("recorded", &|c, q, w| c.time(q, w)), ("rows", facts)], &[]);
                }),
                ("action", &|c, p, v| {
                    c.obj(
                        p,
                        v,
                        &[
                            ("recorded", &|c, q, w| c.time(q, w)),
                            ("actor", &|c, q, w| c.text(q, w)),
                            ("approver", &|c, q, w| c.text(q, w)),
                            ("action_kind", &|c, q, w| c.text(q, w)),
                            ("reason", &|c, q, w| c.text(q, w)),
                            ("task", &|c, q, w| c.text(q, w)),
                            ("on_behalf_of", &|c, q, w| c.text(q, w)),
                            ("facts", facts),
                            ("result", &|c, q, w| c.result(q, w, false)),
                        ],
                        &[],
                    );
                }),
                ("call", &|c, p, v| c.call(p, v, None)),
                ("steps", &|c, p, v| c.many(p, v, &|c, q, w| c.step(q, w))),
                ("message", &|c, p, v| {
                    c.obj(p, v, &[("sender", &|c, q, w| c.text(q, w)), ("received", &|c, q, w| c.time(q, w)), ("text", &|c, q, w| c.text(q, w))], &[]);
                }),
                ("send", &|c, p, v| {
                    c.obj(p, v, &[("mapping", &|c, q, w| c.text(q, w)), ("about", &|c, q, w| c.text(q, w)), ("at", &|c, q, w| c.time(q, w))], &[]);
                }),
                ("result", &|c, p, v| c.message_result(p, v, kind_ref.as_ref())),
                ("reader", &|c, p, v| c.text(p, v)),
                ("read_at", &|c, p, v| c.time(p, v)),
                ("tasks", &|c, p, v| c.map(p, v, &|c, q, w| c.task(q, w), Some(Pat::Label))),
                ("attempts", &|c, p, v| c.many(p, v, &|c, q, w| c.attempt(q, w))),
                ("questions", questions),
            ],
            &[],
        );
        if !x.is_obj() {
            return;
        }
        let k = kind.as_ref().and_then(|k| k.as_str());
        // D-159: a reason may be written on any action of an example.
        if x.has("steps") && kind.as_ref().map(|k| k.as_str() != Some("react")).unwrap_or(false) {
            self.bad(path);
        }
        if k == Some("react") {
            for part in ["action", "call", "questions"] {
                if x.has(part) {
                    self.bad(path);
                }
            }
        }
        let of_a_message = k.map(|k| MESSAGE_KINDS.contains(&k)).unwrap_or(false);
        for part in ["message", "send", "result"] {
            if x.has(part) && !of_a_message {
                self.bad(path);
            }
        }
        if of_a_message {
            for part in ["action", "call", "steps", "questions"] {
                if x.has(part) {
                    self.bad(path);
                }
            }
            if k == Some("message_in") && x.has("send") {
                self.bad(path);
            }
            if k == Some("message_out") && x.has("message") {
                self.bad(path);
            }
            let sender = match x.get("message") {
                Some(m @ J::Obj(_)) => m.get("sender").filter(|s| !matches!(s, J::Null)),
                _ => None,
            };
            if k == Some("answer") && sender.is_some() {
                self.bad(path);
            }
        }
        for part in ["reader", "read_at"] {
            if x.has(part) && k != Some("sees") {
                self.bad(path);
            }
        }
        if k == Some("sees") {
            for part in ["action", "call", "steps", "message", "send", "result"] {
                if x.has(part) {
                    self.bad(path);
                }
            }
        }
        for part in ["tasks", "attempts"] {
            if x.has(part) && k != Some("agent") {
                self.bad(path);
            }
        }
        if k == Some("agent") {
            for part in ["action", "call", "steps", "message", "send", "result", "questions"] {
                if x.has(part) {
                    self.bad(path);
                }
            }
        }
        // A label names one fact of its example.
        let mut lists: Vec<&J> = Vec::new();
        if let Some(f @ J::Obj(_)) = x.get("facts") {
            if let Some(r) = f.get("rows") {
                lists.push(r);
            }
        }
        if let Some(a @ J::Obj(_)) = x.get("action") {
            if let Some(r) = a.get("facts") {
                lists.push(r);
            }
        }
        if let Some(J::Arr(steps)) = x.get("steps") {
            for s in steps {
                if let Some(a @ J::Obj(_)) = s.get("action").filter(|_| s.is_obj()) {
                    if let Some(r) = a.get("facts") {
                        lists.push(r);
                    }
                }
            }
        }
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for list in lists {
            if let J::Arr(rows) = list {
                for f in rows {
                    let label = if f.is_obj() { f.get("label") } else { None };
                    let key = match label {
                        Some(J::Str(s, _)) => {
                            if seen.contains(&format!("s:{s}")) {
                                self.bad(path);
                            }
                            format!("s:{s}")
                        }
                        Some(other) => format!("o:{}", canonical(other)),
                        None => "none".into(),
                    };
                    seen.insert(key);
                }
            }
        }
    }

    pub fn document(&mut self, x: &J) {
        self.obj(
            "module",
            x,
            &[
                ("module", &|c, p, v| c.text_p(p, v, Some(Pat::Module))),
                ("version", &|c, p, v| c.text(p, v)),
                ("forms", &|c, p, v| c.map(p, v, &|c, q, w| c.text_p(q, w, Some(Pat::Integer)), None)),
                ("uses", &|c, p, v| c.map(p, v, &|c, q, w| c.text(q, w), Some(Pat::Module))),
                ("content", &|c, p, v| c.map(p, v, &|c, q, w| c.card(q, w), None)),
                ("applies_to", &|c, p, v| {
                    c.map(p, v, &|c, q, w| c.map(q, w, &|c, r, s| {
                        c.obj(r, s, &[("required", &|c, a, b| c.flag(a, b))], &[]);
                    }, None), None)
                }),
            ],
            &["module", "version", "forms"],
        );
        self.letters(x);
        if x.is_obj() && matches!(x.get("forms"), Some(J::Obj(_))) {
            self.forms(x);
        }
    }

    /// The letters of every name, by the kind of its card (form/02 §2.4,
    /// ADDRESS-2). The names of the system's cards are not the standard's.
    fn letters(&mut self, x: &J) {
        let content = match x.get("content").filter(|_| x.is_obj()) {
            Some(J::Obj(p)) => p,
            _ => return,
        };
        for (name, c) in content {
            if !c.is_obj() {
                continue;
            }
            let form = c.get("form").and_then(|f| f.as_str());
            let pattern = match form {
                Some("concept" | "choice_list") => Some(Pat::Upper),
                Some("property" | "choice" | "computed" | "helper" | "constraint" | "contribution" | "example") => Some(Pat::Label),
                _ => None,
            };
            if let Some(p) = pattern {
                if !crate::json::fault(10) && !exact(p, name) {
                    self.bad(&format!("module.content.{name}"));
                }
            }
            if form == Some("choice_list") {
                if let Some(J::Arr(choices)) = c.get("choices") {
                    let p = if c.get("kind").and_then(|k| k.as_str()) == Some("code") { Pat::Code } else { Pat::Label };
                    for (i, choice) in choices.iter().enumerate() {
                        if let J::Str(s, _) = choice {
                            if !exact(p, s) {
                                self.bad(&format!("module.content.{name}.choices[{i}]"));
                            }
                        }
                    }
                }
            }
        }
    }

    fn forms(&mut self, x: &J) {
        let stated = x.get("forms").unwrap().as_obj().unwrap();
        for (form, version) in stated {
            if !(KNOWN_FORMS.contains(&form.as_str()) && version.as_str() == Some("1")) {
                self.bad("module.forms");
            }
        }
        let mut used: BTreeSet<String> = BTreeSet::new();
        used.insert("module".into());
        let empty = J::Obj(vec![]);
        let content = match x.get("content") {
            Some(c @ J::Obj(_)) => c,
            _ => &empty,
        };
        for (_, c) in content.as_obj().unwrap() {
            let form = match c.get("form") {
                Some(J::Str(f, _)) if c.is_obj() && FORMS.contains(&f.as_str()) => f.as_str(),
                _ => continue,
            };
            used.insert(form.into());
            let kind = c.get("kind").and_then(|k| k.as_str());
            let is_ex = form == "example";
            if form == "property" && (c.has("setting") || c.has("default")) {
                used.insert("setting".into());
            }
            if is_ex && (c.has("call") || matches!(c.get("action"), Some(a @ J::Obj(_)) if a.has("action_kind"))) {
                used.insert("action_kind".into());
            }
            if c.has("formula") || ["example", "reaction", "read_rule", "agent_workflow"].contains(&form) {
                used.insert("formula".into());
            }
            if is_ex && (kind == Some("agent") || c.has("tasks") || c.has("attempts")) {
                used.insert("agent_workflow".into());
                if let Some(J::Arr(attempts)) = c.get("attempts") {
                    if attempts.iter().any(|a| a.is_obj() && a.has("call")) {
                        used.insert("action_kind".into());
                    }
                }
            }
            let steps: Vec<J> = if is_ex {
                match c.get("steps") {
                    Some(J::Arr(s)) => s.clone(),
                    _ => vec![],
                }
            } else {
                vec![]
            };
            if is_ex && (kind == Some("react") || c.has("steps")) {
                used.insert("reaction".into());
            }
            if steps.iter().any(|s| matches!(s.get("action"), Some(a @ J::Obj(_)) if s.is_obj() && a.has("action_kind"))) {
                used.insert("action_kind".into());
            }
            if form == "choice_list" && c.has("ordered") {
                used.insert("ordered_choices".into());
            }
            if is_ex && matches!(kind, Some("message_in" | "answer")) {
                used.insert("incoming_mapping".into());
                if let Some(r @ J::Obj(_)) = c.get("result") {
                    if matches!(r.get("call"), Some(call @ J::Obj(_)) if call.has("action_kind")) {
                        used.insert("action_kind".into());
                    }
                }
            }
            if is_ex && matches!(kind, Some("message_out" | "answer")) {
                used.insert("outgoing_mapping".into());
            }
            if is_ex
                && (kind == Some("sees") || c.has("reader") || c.has("read_at") || matches!(c.get("result"), Some(r @ J::Obj(_)) if r.has("closed")))
            {
                used.insert("read_rule".into());
            }
            if is_ex && matches!(c.get("action"), Some(a @ J::Obj(_)) if a.has("task") || a.has("on_behalf_of")) {
                used.insert("action_parts".into());
            }
        }
        extensions_used(content, &mut used);
        let applies_holds = match x.get("applies_to") {
            None | Some(J::Null) => false,
            Some(J::Obj(p)) => !p.is_empty(),
            Some(J::Arr(a)) => !a.is_empty(),
            Some(J::Str(s, _)) => !s.is_empty(),
            Some(J::Bool(b)) => *b,
            Some(J::Int(i)) => *i != 0,
        };
        if applies_holds {
            used.insert("applies_to".into());
        }
        for form in &used {
            if form != "formula" && !stated.iter().any(|(k, _)| k == form) {
                self.bad("module.forms");
            }
        }
        if used.contains("formula") && !stated.iter().any(|(k, _)| k == "formula") && holds_formula(content) {
            self.bad("module.forms");
        }
    }
}

fn own_settings(w: &J) -> BTreeSet<String> {
    let mut own = BTreeSet::new();
    if let Some(lim @ J::Obj(pairs)) = w.get("limits") {
        for (_, v) in pairs {
            if let J::Str(s, _) = v {
                own.insert(s.clone());
            }
        }
        if let Some(app @ J::Obj(_)) = lim.get("actions_per_period") {
            if let Some(J::Str(s, _)) = app.get("limit") {
                own.insert(s.clone());
            }
        }
        if let Some(J::Obj(of)) = lim.get("only_for") {
            for (_, names) in of {
                if let J::Obj(n) = names {
                    for (_, v) in n {
                        if let J::Str(s, _) = v {
                            own.insert(s.clone());
                        }
                    }
                }
            }
        }
    }
    if let Some(J::Str(s, _)) = w.get("responsible") {
        own.insert(s.clone());
    }
    own
}

fn extensions_used(x: &J, used: &mut BTreeSet<String>) {
    match x {
        J::Obj(pairs) => {
            if x.get("op").and_then(|o| o.as_str()) == Some("call") {
                if let Some(form) = x.get("name").and_then(|n| n.as_str()).and_then(extension_of) {
                    used.insert(form.into());
                }
                if matches!(x.get("named"), Some(n @ J::Obj(_)) if n.has("descending")) {
                    used.insert("order_and_filter".into());
                }
            }
            if x.get("op").and_then(|o| o.as_str()) == Some("get")
                && x.get("name").and_then(|n| n.as_str()).map(|n| ACTION_PARTS.contains(&n)).unwrap_or(false)
                && matches!(x.get("from"), Some(f @ J::Obj(_)) if f.get("op").and_then(|o| o.as_str()) == Some("this_action"))
            {
                used.insert("action_parts".into());
            }
            for (_, v) in pairs {
                extensions_used(v, used);
            }
        }
        J::Arr(a) => a.iter().for_each(|v| extensions_used(v, used)),
        _ => {}
    }
}

fn holds_formula(x: &J) -> bool {
    match x {
        J::Obj(p) => x.has("op") || p.iter().any(|(_, v)| holds_formula(v)),
        J::Arr(a) => a.iter().any(holds_formula),
        _ => false,
    }
}

fn nothing_but_json_text(path: &str, x: &J, problems: &mut Vec<String>) {
    match x {
        J::Null => problems.push(path.to_string()),
        J::Int(_) => problems.push(path.to_string()),
        J::Obj(p) => p.iter().for_each(|(k, v)| nothing_but_json_text(&format!("{path}.{k}"), v, problems)),
        J::Arr(a) => a.iter().enumerate().for_each(|(i, v)| nothing_but_json_text(&format!("{path}[{i}]"), v, problems)),
        _ => {}
    }
}

/// The paths of what is wrong with the form of a document; empty if well formed.
pub fn check(doc: &J) -> Vec<String> {
    let mut c = C::new();
    nothing_but_json_text("module", doc, &mut c.problems);
    c.document(doc);
    crate::standard::standard_rules(doc, &mut c.problems);
    c.problems
}

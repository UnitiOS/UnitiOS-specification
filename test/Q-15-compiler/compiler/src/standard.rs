//! The standard's rules on what is written (D-137): how a name, a call, a
//! value type, a version, a bridge, and a unit are written, as the
//! standard's reader holds one module to them (appendix A §2.4-§2.8;
//! form/02 §2.4; CONCEPT-5; NOTATION-10; NOTATION-15; RELATION-8;
//! ADDRESS-3). Whether a part is there at all is completeness: the
//! compiler's, when it reads a module into its model (model.rs).

use crate::json::{fault, J};
use std::collections::BTreeSet;

// --- Patterns, matched whole.

fn name_piece(c: &[char], mut i: usize) -> Option<usize> {
    if i >= c.len() || !(c[i].is_ascii_alphabetic() || c[i] == '_') {
        return None;
    }
    i += 1;
    while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
        i += 1;
    }
    while i + 1 < c.len() && c[i] == '-' && c[i + 1].is_ascii_alphanumeric() {
        i += 2;
        while i < c.len() && c[i].is_ascii_alphanumeric() {
            i += 1;
        }
    }
    if i < c.len() && (c[i] == '²' || c[i] == '³') {
        i += 1;
    }
    Some(i)
}

/// A name of the notation: pieces joined by `/` or `·`.
fn name_token(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    let mut i = match name_piece(&c, 0) {
        Some(i) => i,
        None => return false,
    };
    while i < c.len() {
        if c[i] != '/' && c[i] != '·' {
            return false;
        }
        i = match name_piece(&c, i + 1) {
            Some(j) => j,
            None => return false,
        };
    }
    true
}

fn local(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

fn python_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn no_space(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(python_space)
}

fn module_address(s: &str) -> bool {
    let ok = |p: &str| !p.is_empty() && p.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    match s.split_once('/') {
        Some((a, b)) => ok(a) && ok(b),
        None => false,
    }
}

fn content_address(s: &str) -> bool {
    let parts: Vec<&str> = s.splitn(3, '/').collect();
    if parts.len() != 3 || !module_address(&format!("{}/{}", parts[0], parts[1])) {
        return false;
    }
    let n = parts[2].as_bytes();
    !n.is_empty() && n[0].is_ascii_alphabetic() && n.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

fn iri(s: &str) -> bool {
    let (scheme, rest) = match s.split_once("://") {
        Some(x) => x,
        None => return false,
    };
    let b = scheme.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_lowercase()
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'+' | b'.' | b'-'))
        && no_space(rest)
}

fn type_to(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'/' | b'-'))
}

fn positive_integer(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b[0] != b'0' && b.iter().all(|c| c.is_ascii_digit())
}

// --- The call forms (appendix A §2.7, NOTATION-15), and format.md's.

type Named = &'static [(&'static str, &'static str, bool)];

fn call_form(name: &str) -> Option<(&'static [&'static str], Named)> {
    const PRECISION: Named = &[("to", "u", true)];
    Some(match name {
        "all" => (&["k", "k p"], &[]),
        "single" | "count" | "exists" | "unit_of" | "before_action" | "not_computable" | "length" | "text" => (&["u"], &[]),
        "each" | "each_merged" | "all_match" | "any_match" | "filter" => (&["u p"], &[]),
        "group" => (&["u"], &[("by", "p", true)]),
        "sum" => (&["u", "u p"], &[]),
        "min" | "max" => (&["u", "u p", "u u"], &[]),
        "power" | "range" | "overlap" | "at" | "append" | "contains" => (&["u u"], &[]),
        "floor_multiple" => (&["u"], &[("of", "u", true)]),
        "difference" => (&["u u s"], &[]),
        "span" => (&["u s"], &[]),
        "split" => (&["u"], &[("step", "u", true)]),
        "history" => (&["u"], &[("in", "u", true)]),
        "convert" => (&["u"], &[("to", "s", true)]),
        "fold" => (&["u"], &[("order_by", "p", false), ("descending", "u", false), ("initial", "u", true), ("step", "p2", true)]),
        "iterate" => (&[""], &[("initial", "u", true), ("step", "p", true), ("until", "p", true), ("limit", "u", true)]),
        "cut" => (&["u"], &[("from", "u", true), ("count", "u", true)]),
        "join" => (&["u"], &[("with", "u", true)]),
        "root" => (&["u u"], PRECISION),
        "exp" | "ln" | "sin" | "cos" | "atan" => (&["u"], PRECISION),
        "pi" => (&[""], PRECISION),
        _ => return None,
    })
}

fn keyword(s: &str) -> bool {
    matches!(s, "this" | "T" | "this_action" | "contributions" | "yes" | "no" | "if" | "then" | "else" | "and" | "or" | "not" | "in" | "let" | "with")
        || call_form(s).is_some()
}

fn is_name(x: Option<&J>) -> bool {
    matches!(x, Some(J::Str(s, _)) if name_token(s) && !keyword(s))
}

fn is_local(x: Option<&J>) -> bool {
    matches!(x, Some(J::Str(s, _)) if local(s) && !keyword(s))
}

fn is_token(x: Option<&J>) -> bool {
    matches!(x, Some(J::Str(s, _)) if name_token(s))
}

fn argument_kind(a: &J) -> &'static str {
    if a.is_obj() && a.has("bind") {
        return match a.get("bind") {
            Some(J::Arr(v)) if v.len() == 1 => "p",
            Some(J::Arr(v)) if v.len() == 2 => "p2",
            _ => "?",
        };
    }
    if a.is_obj() && a.has("unit") {
        return "s";
    }
    if a.is_obj() && a.get("op").and_then(|o| o.as_str()) == Some("name") {
        return "k";
    }
    "u"
}

fn fits(kind: &str, a: &J) -> bool {
    let found = argument_kind(a);
    if kind == "u" {
        found == "u" || found == "k"
    } else {
        found == kind
    }
}

/// What is written of a call fits its form (the well-formed check), or the
/// call is all there (`complete`, the compiler's): every required argument.
fn call_fits(x: &J, name: &str, complete: bool) -> bool {
    let (positional, named_forms) = call_form(name).unwrap();
    let empty: Vec<J> = vec![];
    let args = match x.get("args") {
        Some(J::Arr(a)) => a,
        _ => &empty,
    };
    let no_named: Vec<(String, J)> = vec![];
    let named = match x.get("named") {
        Some(J::Obj(p)) => p,
        _ => &no_named,
    };
    let positional_ok = positional.iter().any(|f| {
        let kinds: Vec<&str> = f.split_whitespace().collect();
        (kinds.len() == args.len() || (!complete && kinds.len() > args.len()))
            && kinds.iter().zip(args.iter()).all(|(k, a)| fits(k, a))
    });
    if !positional_ok {
        return false;
    }
    for (k, v) in named {
        match named_forms.iter().find(|(n, _, _)| n == k) {
            Some((_, kind, _)) if fits(kind, v) => {}
            _ => return false,
        }
    }
    if complete && !named_forms.iter().filter(|(_, _, r)| *r).all(|(n, _, _)| named.iter().any(|(k, _)| k == n)) {
        return false;
    }
    name != "history" || args.is_empty() || args[0].get("op").filter(|_| args[0].is_obj()).and_then(|o| o.as_str()) == Some("get")
}

struct S<'a> {
    problems: &'a mut Vec<String>,
}

impl S<'_> {
    fn bad(&mut self, path: &str) {
        self.problems.push(path.to_string());
    }

    fn formula(&mut self, path: &str, x: &J) {
        let pairs = match x {
            J::Arr(a) => {
                for (i, v) in a.iter().enumerate() {
                    self.formula(&format!("{path}[{i}]"), v);
                }
                return;
            }
            J::Obj(p) => p,
            _ => return,
        };
        let op = x.get("op").and_then(|o| o.as_str());
        let wrong = match op {
            Some("name" | "helper") => !is_name(x.get("name")),
            Some("get" | "with") => !is_token(x.get("name")),
            Some("let") => !is_local(x.get("name")),
            Some("record") => match x.get("parts") {
                Some(J::Arr(parts)) => {
                    let names: Vec<Option<&J>> = parts.iter().filter(|p| p.is_obj()).map(|p| p.get("name")).collect();
                    let texts: BTreeSet<String> = names.iter().map(|n| python_str(*n)).collect();
                    names.iter().any(|n| !is_token(*n)) || texts.len() != names.len()
                }
                _ => false,
            },
            Some("call") => match x.get("name") {
                Some(J::Str(n, _)) if call_form(n).is_some() => !(fault(12) || call_fits(x, n, false)),
                _ => false,
            },
            _ => false,
        };
        if wrong {
            self.bad(path);
        }
        for (k, v) in pairs {
            if k == "bind" {
                if let J::Arr(names) = v {
                    for (i, n) in names.iter().enumerate() {
                        if !is_local(Some(n)) {
                            self.bad(&format!("{path}.bind[{i}]"));
                        }
                    }
                    continue;
                }
            }
            if matches!(v, J::Obj(_) | J::Arr(_)) {
                self.formula(&format!("{path}.{k}"), v);
            }
        }
    }

    fn value_type(&mut self, path: &str, t: Option<&J>, intermediate: bool) {
        let t = match t {
            Some(t @ J::Obj(_)) => t,
            _ => return,
        };
        let kind = match t.get("type") {
            Some(J::Str(k, _)) => k.as_str(),
            _ => return,
        };
        let quantity_known = match t.get("quantity") {
            Some(J::Obj(q)) => q.iter().all(|(k, _)| matches!(k.as_str(), "money" | "duration" | "mass" | "length")),
            _ => true,
        };
        let to_ok = match t.get("to") {
            None => true,
            Some(J::Str(s, _)) => type_to(s),
            Some(_) => false,
        };
        let wrong = (matches!(kind, "reference" | "choice") != t.has("to"))
            || !to_ok
            || (kind != "number" && (t.has("quantity") || t.has("direction")))
            || (kind == "number" && !intermediate && !t.has("direction"))
            || !quantity_known;
        if wrong {
            self.bad(path);
        }
    }

    fn units(&mut self, path: &str, x: &J) {
        let pairs = match x {
            J::Arr(a) => {
                for (i, v) in a.iter().enumerate() {
                    self.units(&format!("{path}[{i}]"), v);
                }
                return;
            }
            J::Obj(p) => p,
            _ => return,
        };
        if let Some(J::Obj(unit)) = x.get("unit") {
            let shape = x.has("number") || (pairs.len() == 1);
            if shape && unit.iter().all(|(_, p)| matches!(p, J::Str(..))) {
                let above = unit.iter().any(|(_, p)| matches!(p, J::Str(s, _) if positive_integer(s)));
                if !above {
                    self.bad(&format!("{path}.unit"));
                }
            }
        }
        for (k, v) in pairs {
            if matches!(v, J::Obj(_) | J::Arr(_)) {
                self.units(&format!("{path}.{k}"), v);
            }
        }
    }
}

/// Every call of the document is all there: the compiler's (completeness).
pub fn calls_complete(x: &J) -> Result<(), String> {
    match x {
        J::Arr(a) => a.iter().try_for_each(calls_complete),
        J::Obj(p) => {
            if let (Some("call"), Some(J::Str(n, _))) = (x.get("op").and_then(|o| o.as_str()), x.get("name")) {
                if call_form(n).is_some() && !fault(12) && !call_fits(x, n, true) {
                    return Err(format!("{n}(…) not complete: an argument its form requires is missing (NOTATION-15)"));
                }
            }
            p.iter().try_for_each(|(_, v)| calls_complete(v))
        }
        _ => Ok(()),
    }
}

/// Python's `str()` of a JSON value, for telling names apart.
fn python_str(x: Option<&J>) -> String {
    match x {
        Some(J::Str(s, _)) => format!("s:{s}"),
        Some(other) => format!("o:{}", crate::json::canonical(other)),
        None => "None".into(),
    }
}

pub fn standard_rules(doc: &J, problems: &mut Vec<String>) {
    if !doc.is_obj() {
        return;
    }
    let mut s = S { problems };
    let text_ok = |x: Option<&J>, f: fn(&str) -> bool| matches!(x, Some(J::Str(v, _)) if f(v));
    if doc.has("version") && !text_ok(doc.get("version"), no_space) {
        s.bad("module.version");
    }
    if doc.has("module") && !text_ok(doc.get("module"), module_address) {
        s.bad("module.module");
    }
    if let Some(J::Obj(uses)) = doc.get("uses") {
        for (m, v) in uses {
            if !(text_ok(Some(v), no_space) && module_address(m)) {
                s.bad(&format!("module.uses.{m}"));
            }
        }
    }
    if let Some(J::Obj(applies)) = doc.get("applies_to") {
        for (concept, props) in applies {
            let props_bad = match props {
                J::Obj(p) => p.iter().any(|(k, _)| !name_token(k)),
                _ => false,
            };
            if !name_token(concept) || props_bad {
                s.bad(&format!("module.applies_to.{concept}"));
            }
        }
    }
    let no_content: Vec<(String, J)> = vec![];
    let content = match doc.get("content") {
        Some(J::Obj(c)) => c,
        _ => &no_content,
    };
    for (name, c) in content {
        if !c.is_obj() {
            continue;
        }
        let path = format!("module.content.{name}");
        let form = c.get("form").and_then(|f| f.as_str()).unwrap_or("");
        if let Some(J::Arr(bridges)) = c.get("bridges") {
            for (i, b) in bridges.iter().enumerate() {
                if let Some(J::Str(t, _)) = b.get("target").filter(|_| b.is_obj()) {
                    if !(content_address(t) || iri(t)) {
                        s.bad(&format!("{path}.bridges[{i}]"));
                    }
                }
            }
        }
        if matches!(form, "concept" | "computed" | "helper" | "constraint" | "choice") {
            for part in ["parent", "concept", "list"] {
                if let Some(J::Str(v, _)) = c.get(part) {
                    if !name_token(v) {
                        s.bad(&format!("{path}.{part}"));
                    }
                }
            }
        }
        if form == "contribution" {
            if let Some(to @ J::Obj(_)) = c.get("to") {
                let ok = is_token(to.get("concept")) && matches!(to.get("property"), Some(J::Str(p, _)) if local(p));
                if !ok {
                    s.bad(&format!("{path}.to"));
                }
            }
        }
        if form == "property" {
            s.value_type(&format!("{path}.type"), c.get("type"), false);
        }
        if form == "computed" || form == "helper" {
            s.value_type(&format!("{path}.result"), c.get("result"), form == "helper");
            if let Some(J::Arr(ps)) = c.get("parameters") {
                for (i, p) in ps.iter().enumerate() {
                    if !is_local(Some(p)) {
                        s.bad(&format!("{path}.parameters[{i}]"));
                    }
                }
            }
        }
    }
    // ADDRESS-3: a name once in a module, cards and the choices of lists alike.
    let mut seen: BTreeSet<&str> = content.iter().map(|(k, _)| k.as_str()).collect();
    for (name, c) in content {
        if c.is_obj() && c.get("form").and_then(|f| f.as_str()) == Some("choice_list") {
            if let Some(J::Arr(choices)) = c.get("choices") {
                for (i, choice) in choices.iter().enumerate() {
                    if let J::Str(ch, _) = choice {
                        if !seen.insert(ch.as_str()) {
                            s.bad(&format!("module.content.{name}.choices[{i}]"));
                        }
                    }
                }
            }
        }
    }
    s.formula("module", doc);
    s.units("module", doc);
}

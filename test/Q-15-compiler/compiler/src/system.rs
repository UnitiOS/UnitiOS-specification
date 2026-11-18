//! The system's forms in the linker: which parts of a card are names, by
//! form, from the draft format (test/Q-15-module-format/format.md). Written
//! apart from the reference side (tool/system_dump.py), and compared with it.

use crate::json::J;
use crate::link::written_names;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
pub enum How {
    /// Looked up in the set, from the card's module, as a formula looks a name up.
    Set,
    /// A card of the card's own module.
    Local,
    /// A name written in a formula, looked up in the set.
    Formula,
}

pub const SYSTEM_FORMS: [&str; 6] = ["action_kind", "reaction", "outgoing_mapping", "incoming_mapping", "read_rule", "agent_workflow"];

struct Out(Vec<(String, How, String)>);

impl Out {
    fn at(&mut self, path: String, how: How, x: Option<&J>) {
        if let Some(J::Str(s, _)) = x {
            self.0.push((path, how, s.clone()));
        }
    }
    fn formula(&mut self, path: &str, x: Option<&J>) {
        let mut names = BTreeSet::new();
        if let Some(x) = x {
            written_names(x, &mut names);
        }
        for n in names {
            self.0.push((format!("{path}#{n}"), How::Formula, n));
        }
    }
}

fn pairs(x: Option<&J>) -> &[(String, J)] {
    match x {
        Some(J::Obj(p)) => p,
        _ => &[],
    }
}

fn items(x: Option<&J>) -> &[J] {
    match x {
        Some(J::Arr(a)) => a,
        _ => &[],
    }
}

fn get<'a>(x: Option<&'a J>, k: &str) -> Option<&'a J> {
    x.filter(|v| v.is_obj()).and_then(|v| v.get(k))
}

fn fields(out: &mut Out, path: &str, fs: Option<&J>) {
    for (k, x) in pairs(fs) {
        out.at(format!("{path}.{k}.property"), How::Set, x.get("property").filter(|_| x.is_obj()));
        out.at(format!("{path}.{k}.each"), How::Set, x.get("each").filter(|_| x.is_obj()));
        if let Some(f @ J::Obj(_)) = get(Some(x), "fields") {
            fields(out, &format!("{path}.{k}.fields"), Some(f));
        }
    }
}

/// Every name a card refers to: (path, how, name).
pub fn refs(form: &str, c: &J) -> Vec<(String, How, String)> {
    let mut out = Out(Vec::new());
    let c = Some(c);
    match form {
        "property" => {
            out.at("default.choice".into(), How::Set, get(get(c, "default"), "choice"));
        }
        "action_kind" => {
            for (e, x) in pairs(get(c, "entities")) {
                out.at(format!("entities.{e}.concept"), How::Set, get(Some(x), "concept"));
            }
            for (g, x) in pairs(get(c, "given")) {
                out.at(format!("given.{g}.property"), How::Set, get(Some(x), "property"));
            }
            for (e, props) in pairs(get(c, "fixed")) {
                for (p, x) in pairs(Some(props)) {
                    if !crate::json::fault(8) {
                        out.0.push((format!("fixed.{e}.{p}"), How::Set, p.clone()));
                    }
                    out.at(format!("fixed.{e}.{p}.value.choice"), How::Set, get(get(Some(x), "value"), "choice"));
                }
            }
        }
        "reaction" => {
            out.at("concept".into(), How::Set, get(c, "concept"));
            if let Some(f) = get(c, "condition") {
                out.formula("condition", Some(f));
            }
            let q = get(c, "consequence");
            for part in ["action_kind", "mapping", "workflow"] {
                out.at(format!("consequence.{part}"), How::Local, get(q, part));
            }
            for part in ["entities", "given"] {
                for (k, x) in pairs(get(q, part)) {
                    out.formula(&format!("consequence.{part}.{k}"), Some(x));
                }
            }
            if let Some(g) = get(c, "gather") {
                out.formula("gather.key", get(Some(g), "key"));
            }
        }
        "outgoing_mapping" => {
            out.at("concept".into(), How::Set, get(c, "concept"));
            for part in ["recipient", "system", "address"] {
                out.at(format!("destination.{part}"), How::Set, get(get(c, "destination"), part));
            }
            fields(&mut out, "fields", get(c, "fields"));
            out.at("answer".into(), How::Local, get(c, "answer"));
        }
        "incoming_mapping" => {
            out.at("sender".into(), How::Set, get(c, "sender"));
            out.at("action_kind".into(), How::Local, get(c, "action_kind"));
            for (e, x) in pairs(get(c, "entities")) {
                for part in ["find", "find_or_create"] {
                    out.at(format!("entities.{e}.{part}"), How::Set, get(Some(x), part));
                }
            }
            for (g, x) in pairs(get(c, "given")) {
                let x = Some(x);
                out.at(format!("given.{g}.find"), How::Set, get(x, "find"));
                out.at(format!("given.{g}.otherwise"), How::Set, get(x, "otherwise"));
                for (i, row) in items(get(x, "codes")).iter().enumerate() {
                    out.at(format!("given.{g}.codes[{i}].choice"), How::Set, get(Some(row), "choice"));
                }
                out.at(format!("given.{g}.value.choice"), How::Set, get(get(x, "value"), "choice"));
            }
        }
        "read_rule" => {
            let a = get(c, "applies_to");
            out.at("applies_to.concept".into(), How::Set, get(a, "concept"));
            for (i, p) in items(get(a, "properties")).iter().enumerate() {
                out.at(format!("applies_to.properties[{i}]"), How::Set, Some(p));
            }
            if let Some(f) = get(c, "condition") {
                out.formula("condition", Some(f));
            }
        }
        "agent_workflow" => {
            for (k, x) in pairs(get(c, "may_see")) {
                let a = get(Some(x), "applies_to");
                out.at(format!("may_see.{k}.applies_to.concept"), How::Set, get(a, "concept"));
                for (i, p) in items(get(a, "properties")).iter().enumerate() {
                    out.at(format!("may_see.{k}.applies_to.properties[{i}]"), How::Set, Some(p));
                }
                if let Some(f) = get(Some(x), "condition") {
                    out.formula(&format!("may_see.{k}.condition"), Some(f));
                }
            }
            for (k, x) in pairs(get(c, "may_do")) {
                out.0.push((format!("may_do.{k}"), How::Local, k.clone()));
                for (i, s) in items(get(Some(x), "settings")).iter().enumerate() {
                    out.at(format!("may_do.{k}.settings[{i}]"), How::Set, Some(s));
                }
            }
            let lim = get(c, "limits");
            for (k, x) in pairs(get(lim, "value_of")) {
                out.0.push((format!("limits.value_of.{k}"), How::Local, k.clone()));
                out.at(format!("limits.value_of.{k}.property"), How::Set, get(Some(x), "property"));
            }
            for part in ["value_per_action", "total_per_task", "actions_per_task", "task_life"] {
                out.at(format!("limits.{part}"), How::Set, get(lim, part));
            }
            out.at("limits.actions_per_period.limit".into(), How::Set, get(get(lim, "actions_per_period"), "limit"));
            for (k, x) in pairs(get(lim, "only_for")) {
                out.0.push((format!("limits.only_for.{k}"), How::Local, k.clone()));
                for (e, s) in pairs(Some(x)) {
                    out.at(format!("limits.only_for.{k}.{e}"), How::Set, Some(s));
                }
            }
            out.at("responsible".into(), How::Set, get(c, "responsible"));
            out.at("summary".into(), How::Local, get(c, "summary"));
        }
        _ => {}
    }
    out.0
}

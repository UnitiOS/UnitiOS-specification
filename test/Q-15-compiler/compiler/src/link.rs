//! The linker: a pool of modules read together, the module set of one
//! module, the lookup of names, and the neutral dump of the linked model.
//! Follows the standard's rules as the reference calculator applies them
//! (form/02, appendix A §2.5, form/08 §2.2, 06 §2.11, CONCEPT-8, VALUE-13,
//! RELATION-12, CALC-17, CALC-32, NOTATION-9).

use crate::json::{obj, J};
use crate::model::{value_type_json, Item, Kind, Module, ValueType};
use std::collections::{BTreeMap, BTreeSet};

pub type Err = String;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct At {
    pub m: usize, // the module in the pool
    pub i: usize, // the item in the module
}

pub struct Pool {
    pub modules: Vec<Module>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Want {
    Any,
    Concept,
    ChoiceList,
    Rule,
    PropertyOrRule,
}

fn fits(kind: &Kind, want: Want) -> bool {
    match want {
        Want::Any => true,
        Want::Concept => *kind == Kind::Concept,
        Want::ChoiceList => *kind == Kind::ChoiceList,
        Want::Rule => kind.is_rule(),
        Want::PropertyOrRule => *kind == Kind::Property || kind.is_rule(),
    }
}

impl Pool {
    pub fn new(modules: Vec<Module>) -> Result<Pool, Err> {
        let mut seen = BTreeSet::new();
        for m in &modules {
            if !seen.insert((m.address.clone(), m.version.clone())) {
                return Err(format!("module {} is written twice", m.full_name()));
            }
        }
        let pool = Pool { modules };
        pool.check_bridges()?;
        pool.check_added_choices()?;
        pool.check_required()?;
        Ok(pool)
    }

    pub fn item(&self, a: At) -> &Item {
        &self.modules[a.m].content[a.i]
    }
    pub fn address(&self, a: At) -> String {
        format!("{}/{}", self.modules[a.m].address, self.item(a).name)
    }

    pub fn used(&self, m: usize) -> Result<Vec<usize>, Err> {
        let mut out = Vec::new();
        for (address, version) in &self.modules[m].uses {
            match self.modules.iter().position(|x| &x.address == address && &x.version == version) {
                Some(i) => out.push(i),
                None => {
                    return Err(format!("{} uses {address}@{version}, which was not read", self.modules[m].full_name()))
                }
            }
        }
        Ok(out)
    }

    /// `find_optional`: the name as module `m` sees it.
    pub fn find_optional(&self, m: usize, writing: &str) -> Result<Option<At>, Err> {
        let mut scope = vec![m];
        scope.extend(self.used(m)?);
        if let Some(pos) = writing.rfind('/') {
            let (address, name) = (&writing[..pos], &writing[pos + 1..]);
            for &x in &scope {
                if self.modules[x].address == address {
                    return Ok(self.modules[x].index.get(name).map(|&i| At { m: x, i }));
                }
            }
            return Err(format!("{writing}: module {address} is not used by {} (CALC-17)", self.modules[m].address));
        }
        let found: Vec<At> = scope
            .iter()
            .filter_map(|&x| self.modules[x].index.get(writing).map(|&i| At { m: x, i }))
            .collect();
        if found.len() > 1 && !crate::json::fault(4) {
            return Err(format!("{writing} is in more than one module; write its full address (NOTATION-9)"));
        }
        Ok(found.first().copied())
    }

    pub fn find(&self, m: usize, writing: &str, want: Want) -> Result<At, Err> {
        match self.find_optional(m, writing)? {
            None => Err(format!("unknown name from {}: {writing}", self.modules[m].address)),
            Some(a) if !fits(&self.item(a).kind, want) => Err(format!("{writing} is not of the kind asked")),
            Some(a) => Ok(a),
        }
    }

    pub fn choice_list_of(&self, a: At) -> Result<At, Err> {
        let list = self.item(a).list.clone().ok_or("a choice names its list")?;
        self.find(a.m, &list, Want::ChoiceList)
    }

    fn check_bridges(&self) -> Result<(), Err> {
        for m in &self.modules {
            for e in &m.content {
                for (relation, destination) in &e.bridges {
                    if destination.contains("://") {
                        continue;
                    }
                    let (address, name) = match destination.rfind('/') {
                        Some(p) => (&destination[..p], &destination[p + 1..]),
                        None => ("", destination.as_str()),
                    };
                    let candidates: Vec<&Module> = self.modules.iter().filter(|x| x.address == address).collect();
                    if candidates.is_empty() {
                        continue;
                    }
                    let other: Vec<&Item> = candidates.iter().filter_map(|x| x.item(name)).collect();
                    if other.is_empty() {
                        return Err(format!("{}: {relation} {destination} does not exist", e.name));
                    }
                    if other.iter().any(|x| x.kind.class() != e.kind.class()) {
                        return Err(format!("{}: {relation} {destination} is not content of the same kind (RELATION-12)", e.name));
                    }
                }
            }
        }
        Ok(())
    }

    fn check_added_choices(&self) -> Result<(), Err> {
        for (mi, m) in self.modules.iter().enumerate() {
            for (i, e) in m.content.iter().enumerate() {
                if e.kind == Kind::Choice && e.list.as_deref().map(|l| l.contains('/')).unwrap_or(false) {
                    let list = self.choice_list_of(At { m: mi, i })?;
                    let l = self.item(list);
                    let open = l.list_kind.as_deref() == Some("open");
                    if self.modules[list.m].address != m.address && !open {
                        return Err(format!("{}: the list is closed (VALUE-13)", e.name));
                    }
                }
            }
        }
        Ok(())
    }

    fn check_required(&self) -> Result<(), Err> {
        for (mi, m) in self.modules.iter().enumerate() {
            let owner = m.address.split('/').next().unwrap_or("");
            for b in &m.applies_to {
                if !b.properties.iter().any(|(_, r)| *r) {
                    continue;
                }
                let concept = match self.find(mi, &b.concept, Want::Concept) {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                if self.modules[concept.m].address.split('/').next().unwrap_or("") != owner {
                    return Err(format!("{}: required property for a concept of another party (CONCEPT-8)", m.full_name()));
                }
            }
        }
        Ok(())
    }

    /// The module set of a module: it and every module it uses (form/08 §2.2).
    pub fn installed(&self, top: usize) -> Result<Vec<usize>, Err> {
        let mut result: Vec<usize> = Vec::new();
        fn visit(p: &Pool, x: usize, result: &mut Vec<usize>) -> Result<(), Err> {
            if result.contains(&x) {
                return Ok(());
            }
            for &other in result.iter() {
                if p.modules[other].address == p.modules[x].address {
                    return Err(format!("two versions of {} in one module set", p.modules[x].address));
                }
            }
            result.push(x);
            for y in p.used(x)? {
                visit(p, y, result)?;
            }
            Ok(())
        }
        visit(self, top, &mut result)?;
        Ok(result)
    }

    fn concept_at(&self, address: &str, installed: &[usize]) -> Option<At> {
        let pos = address.rfind('/')?;
        let (module_address, name) = (&address[..pos], &address[pos + 1..]);
        for &m in installed {
            if self.modules[m].address == module_address {
                let i = *self.modules[m].index.get(name)?;
                return if self.modules[m].content[i].kind == Kind::Concept { Some(At { m, i }) } else { None };
            }
        }
        None
    }

    pub fn ancestors(&self, address: &str, installed: &[usize]) -> Result<Vec<String>, Err> {
        let mut result = if crate::json::fault(5) { vec![] } else { vec![address.to_string()] };
        let mut k = self.concept_at(address, installed);
        while let Some(at) = k {
            let parent = match &self.item(at).parent {
                Some(p) => p.clone(),
                None => break,
            };
            let p = self.find(at.m, &parent, Want::Concept)?;
            let pa = self.address(p);
            if result.contains(&pa) {
                return Err(format!("parent chain loops at {pa} (CONCEPT-10)"));
            }
            result.push(pa);
            k = Some(p);
        }
        Ok(result)
    }

    /// CALC-32, and the owner of the destination, as the evaluator checks them.
    pub fn destination(&self, s: At) -> Result<(At, At), Err> {
        let (c, p) = self.item(s).to.clone().ok_or("a contribution names where it goes")?;
        let concept = self.find(s.m, &c, Want::Concept)?;
        let destination = self.find(s.m, &p, Want::Rule)?;
        let d = self.item(destination);
        if d.kind != Kind::Rule("computed".into()) || d.open != Some(true) {
            return Err(format!("{} contributes to a property that is not an open computed property (CALC-32)", self.item(s).name));
        }
        let owner = self.find(destination.m, d.concept.as_deref().ok_or("a computed property names its concept")?, Want::Concept)?;
        if owner != concept {
            return Err(format!("{}: the destination does not belong to the concept", self.item(s).name));
        }
        Ok((concept, destination))
    }

    fn value_type(&self, m: usize, t: &ValueType) -> Result<J, Err> {
        let to = match &t.to {
            Some(to) => {
                let want = if t.type_name == "choice" { Want::ChoiceList } else { Want::Concept };
                Some(self.address(self.find(m, to, want)?))
            }
            None => None,
        };
        Ok(value_type_json(t, to))
    }

    fn item_dump(&self, a: At) -> Result<J, Err> {
        let e = self.item(a);
        let mut parts: Vec<(&str, J)> = vec![("kind", J::s(&e.kind.name()))];
        for (k, v) in &e.texts {
            parts.push((k.as_str(), v.clone()));
        }
        if !e.bridges.is_empty() {
            let mut b: Vec<(String, String)> = e.bridges.clone();
            b.sort();
            parts.push(("bridges", J::Arr(b.into_iter().map(|(r, t)| J::Arr(vec![J::s(&r), J::s(&t)])).collect())));
        }
        match &e.kind {
            Kind::Concept => {
                if let Some(p) = &e.parent {
                    parts.push(("parent", J::s(&self.address(self.find(a.m, p, Want::Concept)?))));
                }
            }
            Kind::Property => {
                parts.push(("type", self.value_type(a.m, e.value_type.as_ref().unwrap())?));
                if let Some(p) = e.personal {
                    parts.push(("personal", J::Bool(p)));
                }
            }
            Kind::ChoiceList => {
                parts.push(("list_kind", J::s(e.list_kind.as_deref().unwrap_or("closed"))));
                parts.push(("own_choices", J::Arr(e.own_choices.iter().map(|c| J::s(c)).collect())));
            }
            Kind::Choice => {
                parts.push(("list", J::s(&self.address(self.choice_list_of(a)?))));
            }
            Kind::Rule(kind) => {
                parts.push(("formula", e.formula.clone().unwrap()));
                if let Some(c) = &e.concept {
                    parts.push(("concept", J::s(&self.address(self.find(a.m, c, Want::Concept)?))));
                }
                if !e.parameters.is_empty() {
                    parts.push(("parameters", J::Arr(e.parameters.iter().map(|p| J::s(p)).collect())));
                }
                if let Some(r) = &e.result {
                    parts.push(("result", self.value_type(a.m, r)?));
                }
                if let Some(o) = e.open {
                    parts.push(("open", J::Bool(o)));
                }
                if kind == "contribution" || e.to.is_some() {
                    let (c, d) = self.destination(a)?;
                    parts.push(("to", obj(vec![("concept", J::s(&self.address(c))), ("property", J::s(&self.address(d)))])));
                }
                if !e.message.is_empty() {
                    let mut msg = e.message.clone();
                    msg.sort();
                    parts.push(("message", J::Obj(msg.into_iter().map(|(k, v)| (k, J::s(&v))).collect())));
                }
            }
            _ => {}
        }
        Ok(obj(parts))
    }

    fn lookup(&self, m: usize, writing: &str) -> J {
        match self.find_optional(m, writing) {
            Err(e) => obj(vec![("error", J::s(if e.contains("NOTATION-9") { "ambiguous" } else { "not_used" }))]),
            Ok(None) => J::Null,
            Ok(Some(a)) => obj(vec![("address", J::s(&self.address(a))), ("kind", J::s(&self.item(a).kind.name()))]),
        }
    }

    pub fn dump(&self, top: usize) -> J {
        match self.dump_set(top) {
            Ok(j) => j,
            Err(e) => obj(vec![
                ("verdict", J::s("refused")),
                ("set_of", J::s(&self.modules[top].full_name())),
                ("reason", J::s(&e)),
            ]),
        }
    }

    fn dump_set(&self, top: usize) -> Result<J, Err> {
        let installed = self.installed(top)?;
        let mut items: BTreeMap<String, J> = BTreeMap::new();
        let mut names: BTreeMap<String, J> = BTreeMap::new();
        let mut depends: BTreeMap<String, J> = BTreeMap::new();
        for &m in &installed {
            let module = &self.modules[m];
            let mut written: BTreeSet<String> = BTreeSet::new();
            for (i, e) in module.content.iter().enumerate() {
                if e.kind == Kind::Example || matches!(e.kind, Kind::System(_)) {
                    continue;
                }
                let at = At { m, i };
                items.insert(self.address(at), self.item_dump(at)?);
                if let Some(f) = &e.formula {
                    written_names(f, &mut written);
                }
            }
            for a in &module.applies_to {
                written.insert(a.concept.clone());
                for (p, _) in &a.properties {
                    written.insert(p.clone());
                }
            }
            let table: Vec<(String, J)> = written.iter().map(|w| (w.clone(), self.lookup(m, w))).collect();
            for e in &module.content {
                if let (true, Some(f)) = (e.kind.is_rule(), &e.formula) {
                    let mut found = BTreeSet::new();
                    written_names(f, &mut found);
                    let mut reads: BTreeSet<String> = BTreeSet::new();
                    for w in &found {
                        if let Some((_, hit)) = table.iter().find(|(k, _)| k == w) {
                            if let (Some(a), Some(k)) = (hit.get("address"), hit.get("kind")) {
                                if matches!(k.as_str(), Some("property" | "computed" | "helper")) {
                                    reads.insert(a.as_str().unwrap().to_string());
                                }
                            }
                        }
                    }
                    if uses_contributions(f) {
                        reads.insert("contributions".into());
                    }
                    depends.insert(format!("{}/{}", module.address, e.name), J::Arr(reads.into_iter().map(|r| J::s(&r)).collect()));
                }
            }
            names.insert(module.full_name(), J::Obj(table));
        }

        // applies to
        let mut applies: BTreeMap<String, BTreeMap<String, (Vec<String>, bool)>> = BTreeMap::new();
        for &m in &installed {
            for a in &self.modules[m].applies_to {
                let concept = self.address(self.find(m, &a.concept, Want::Concept)?);
                for (name, required) in &a.properties {
                    let target = self.address(self.find(m, name, Want::PropertyOrRule)?);
                    let entry = applies.entry(concept.clone()).or_default().entry(target).or_insert((Vec::new(), false));
                    entry.0.push(self.modules[m].full_name());
                    entry.1 = entry.1 || *required;
                }
            }
        }
        let applies_json = J::Obj(
            applies
                .into_iter()
                .map(|(c, props)| {
                    (
                        c,
                        J::Obj(
                            props
                                .into_iter()
                                .map(|(p, (mut from, req))| {
                                    from.sort();
                                    (p, obj(vec![("from", J::Arr(from.iter().map(|f| J::s(f)).collect())), ("required", J::Bool(req))]))
                                })
                                .collect(),
                        ),
                    )
                })
                .collect(),
        );

        // choices
        let mut choices: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for &m in &installed {
            for (i, e) in self.modules[m].content.iter().enumerate() {
                if e.kind == Kind::ChoiceList {
                    let list = choices.entry(self.address(At { m, i })).or_default();
                    for c in &e.own_choices {
                        list.push(format!("{}/{c}", self.modules[m].address));
                    }
                }
            }
        }
        for &m in &installed {
            for (i, e) in self.modules[m].content.iter().enumerate() {
                if e.kind == Kind::Choice {
                    let at = At { m, i };
                    let list = self.address(self.choice_list_of(at)?);
                    let address = self.address(at);
                    let added = !list.starts_with(&format!("{}/", self.modules[m].address));
                    if added && crate::json::fault(6) {
                        continue;
                    }
                    let l = choices.entry(list).or_default();
                    if !l.contains(&address) {
                        l.push(address);
                    }
                }
            }
        }
        let choices_json = J::Obj(
            choices
                .into_iter()
                .map(|(k, mut v)| {
                    v.sort();
                    (k, J::Arr(v.iter().map(|c| J::s(c)).collect()))
                })
                .collect(),
        );

        // ancestors
        let mut ancestors: BTreeMap<String, J> = BTreeMap::new();
        for &m in &installed {
            for (i, e) in self.modules[m].content.iter().enumerate() {
                if e.kind == Kind::Concept {
                    let a = self.address(At { m, i });
                    let chain = self.ancestors(&a, &installed)?;
                    ancestors.insert(a, J::Arr(chain.iter().map(|c| J::s(c)).collect()));
                }
            }
        }

        // contributions
        let mut contributions: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for &m in &installed {
            for (i, e) in self.modules[m].content.iter().enumerate() {
                if e.kind == Kind::Rule("computed".into()) && e.open == Some(true) {
                    contributions.entry(self.address(At { m, i })).or_default();
                }
            }
        }
        let mut dropped = !crate::json::fault(7);
        for &m in &installed {
            for (i, e) in self.modules[m].content.iter().enumerate() {
                if e.kind == Kind::Rule("contribution".into()) && !std::mem::replace(&mut dropped, true) {
                    continue;
                }
                if e.kind == Kind::Rule("contribution".into()) {
                    let at = At { m, i };
                    let (_, d) = self.destination(at)?;
                    contributions.entry(self.address(d)).or_default().push(self.address(at));
                }
            }
        }
        let contributions_json = J::Obj(
            contributions
                .into_iter()
                .map(|(k, mut v)| {
                    v.sort();
                    (k, J::Arr(v.iter().map(|c| J::s(c)).collect()))
                })
                .collect(),
        );

        let mut modules: Vec<String> = installed.iter().map(|&m| self.modules[m].full_name()).collect();
        modules.sort();
        let examples = installed
            .iter()
            .map(|&m| self.modules[m].content.iter().filter(|e| e.kind == Kind::Example).count())
            .sum::<usize>();

        // the system's forms: every name a card refers to, resolved
        let mut system: Vec<(String, J)> = Vec::new();
        for &m in &installed {
            for e in &self.modules[m].content {
                let form = match e.card.get("form").filter(|_| e.card.is_obj()).and_then(|f| f.as_str()) {
                    Some(f) => f.to_string(),
                    None => continue,
                };
                let marked = (form == "property" && (e.card.has("setting") || e.card.has("default")))
                    || (form == "choice_list" && e.card.has("ordered"));
                if !crate::system::SYSTEM_FORMS.contains(&form.as_str()) && !marked {
                    continue;
                }
                let mut entry = vec![("form", J::s(&form))];
                if form == "property" {
                    entry.push(("setting", J::Bool(e.card.get("setting").map(|s| s.is_true()).unwrap_or(false))));
                }
                if form == "choice_list" {
                    entry.push(("ordered", J::Bool(true)));
                }
                let mut found: Vec<(String, J)> = Vec::new();
                for (path, how, n) in crate::system::refs(&form, &e.card) {
                    let r = match how {
                        crate::system::How::Local if crate::json::fault(9) => self.lookup(m, &n),
                        crate::system::How::Local => match self.modules[m].index.get(&n).map(|&i| &self.modules[m].content[i].card) {
                            Some(c @ J::Obj(_)) => obj(vec![("local", c.get("form").cloned().unwrap_or(J::Null))]),
                            _ => J::Null,
                        },
                        _ => self.lookup(m, &n),
                    };
                    found.retain(|(p, _)| *p != path);
                    found.push((path, r));
                }
                entry.push(("refs", J::Obj(found)));
                system.push((format!("{}/{}", self.modules[m].address, e.name), obj(entry)));
            }
        }

        let mut parts = vec![
            ("verdict", J::s("accepted")),
            ("set_of", J::s(&self.modules[top].full_name())),
            ("modules", J::Arr(modules.iter().map(|m| J::s(m)).collect())),
            ("items", J::Obj(items.into_iter().collect())),
            ("names", J::Obj(names.into_iter().collect())),
            ("applies_to", applies_json),
            ("choices", choices_json),
            ("ancestors", J::Obj(ancestors.into_iter().collect())),
            ("contributions", contributions_json),
            ("depends", J::Obj(depends.into_iter().collect())),
            ("examples", J::Int(examples as i64)),
        ];
        if !system.is_empty() {
            parts.push(("system", J::Obj(system)));
        }
        Ok(obj(parts))
    }
}

/// Every name a formula looks up: after a dot, of a helper, or alone.
pub fn written_names(x: &J, out: &mut BTreeSet<String>) {
    match x {
        J::Obj(pairs) => {
            if matches!(x.get("op").and_then(|o| o.as_str()), Some("get" | "helper" | "name")) {
                if let Some(n) = x.get("name").and_then(|n| n.as_str()) {
                    out.insert(n.to_string());
                }
            }
            for (_, v) in pairs {
                written_names(v, out);
            }
        }
        J::Arr(a) => a.iter().for_each(|v| written_names(v, out)),
        _ => {}
    }
}

pub fn uses_contributions(x: &J) -> bool {
    match x {
        J::Obj(pairs) => x.get("op").and_then(|o| o.as_str()) == Some("contributions") || pairs.iter().any(|(_, v)| uses_contributions(v)),
        J::Arr(a) => a.iter().any(uses_contributions),
        _ => false,
    }
}

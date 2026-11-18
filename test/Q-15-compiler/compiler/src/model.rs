//! The intermediate representation: one module version, read from its
//! document. Names are kept as written; the linker looks them up.

use crate::json::{obj, J};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Concept,
    Property,
    ChoiceList,
    Choice,
    Rule(String), // computed, helper, constraint, contribution
    Example,
    System(String), // a form of the system: action_kind, reaction, ...
}

impl Kind {
    pub fn name(&self) -> String {
        match self {
            Kind::Concept => "concept".into(),
            Kind::Property => "property".into(),
            Kind::ChoiceList => "choice_list".into(),
            Kind::Choice => "choice".into(),
            Kind::Rule(k) => k.clone(),
            Kind::Example => "example".into(),
            Kind::System(k) => k.clone(),
        }
    }
    /// The class of the reference calculator, for RELATION-12.
    pub fn class(&self) -> &'static str {
        match self {
            Kind::Concept => "Concept",
            Kind::Property => "Property",
            Kind::ChoiceList => "ChoiceList",
            Kind::Choice => "ChoiceItem",
            Kind::Rule(_) => "Rule",
            Kind::Example => "Example",
            Kind::System(_) => "System",
        }
    }
    pub fn is_rule(&self) -> bool {
        matches!(self, Kind::Rule(_))
    }
}

#[derive(Clone, Debug)]
pub struct ValueType {
    pub type_name: String,
    pub to: Option<String>,
    pub quantity: Vec<(String, i64)>,
    pub direction: Option<String>,
    pub many: bool,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    pub texts: Vec<(String, J)>, // label, definition, includes, excludes, note
    pub bridges: Vec<(String, String)>,
    pub parent: Option<String>,
    pub value_type: Option<ValueType>,
    pub personal: Option<bool>,
    pub list_kind: Option<String>,
    pub own_choices: Vec<String>,
    pub list: Option<String>,
    pub formula: Option<J>, // already at the level of meaning
    pub concept: Option<String>,
    pub parameters: Vec<String>,
    pub result: Option<ValueType>,
    pub open: Option<bool>,
    pub to: Option<(String, String)>,
    pub message: Vec<(String, String)>,
    pub card: J, // the card as written, for the system's forms
}

#[derive(Clone, Debug)]
pub struct AppliesTo {
    pub concept: String,
    pub properties: Vec<(String, bool)>,
}

#[derive(Clone, Debug)]
pub struct Module {
    pub address: String,
    pub version: String,
    pub uses: Vec<(String, String)>,
    pub content: Vec<Item>,
    pub index: BTreeMap<String, usize>,
    pub applies_to: Vec<AppliesTo>,
}

impl Module {
    pub fn full_name(&self) -> String {
        format!("{}@{}", self.address, self.version)
    }
    pub fn item(&self, name: &str) -> Option<&Item> {
        self.index.get(name).map(|&i| &self.content[i])
    }
}

// --- Exact numbers -----------------------------------------------------------

pub fn decimal(text: &str) -> Result<BigRational, String> {
    let (neg, body) = match text.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, text),
    };
    let (int, frac) = match body.split_once('.') {
        Some((a, b)) => (a, b),
        None => (body, ""),
    };
    if int.is_empty() || !int.bytes().all(|c| c.is_ascii_digit()) || !frac.bytes().all(|c| c.is_ascii_digit()) {
        return Err(format!("not a number: {text}"));
    }
    let digits: BigInt = format!("{int}{frac}").parse().map_err(|_| format!("not a number: {text}"))?;
    let scale = BigInt::from(10u32).pow(frac.len() as u32);
    let x = BigRational::new(digits, scale);
    Ok(if neg { -x } else { x })
}

pub fn fraction_text(x: &BigRational) -> String {
    format!("{}/{}", x.numer(), x.denom())
}

fn powers(x: &J) -> Result<J, String> {
    let mut parts: Vec<(String, i64)> = Vec::new();
    for (k, v) in x.as_obj().ok_or("a unit is an object")? {
        let p: i64 = v.as_str().ok_or("a power is a text")?.parse().map_err(|_| "a power is a whole number")?;
        if p != 0 {
            parts.push((k.clone(), p));
        }
    }
    parts.sort();
    Ok(J::Obj(parts.into_iter().map(|(k, p)| (k, J::Str(p.to_string(), false))).collect()))
}

/// A fixed value at the level of meaning: a number as a reduced fraction.
pub fn value(x: &J) -> Result<J, String> {
    if let Some(n) = x.get("number") {
        let f = decimal(n.as_str().ok_or("a number is a text")?)?;
        let mut parts = vec![("number", J::s(&fraction_text(&f)))];
        if let Some(u) = x.get("unit") {
            let p = powers(u)?;
            if !p.as_obj().unwrap().is_empty() {
                parts.push(("unit", p));
            }
        }
        return Ok(obj(parts));
    }
    if let Some(n) = x.get("percent") {
        let f = decimal(n.as_str().ok_or("a percent is a text")?)? / BigRational::from_integer(BigInt::from(100));
        return Ok(obj(vec![("number", J::s(&fraction_text(&f)))]));
    }
    if let Some(t) = x.get("text") {
        let mut parts = vec![("text", t.clone())];
        if let Some(l) = x.get("lang") {
            parts.push(("lang", l.clone()));
        }
        return Ok(obj(parts));
    }
    for k in ["yes_no", "date", "instant"] {
        if let Some(v) = x.get(k) {
            return Ok(obj(vec![(k, v.clone())]));
        }
    }
    Err(format!("a fixed value of an unknown kind: {}", crate::json::canonical(x)))
}

/// A formula tree at the level of meaning: only fixed values and units change.
pub fn meaning(x: &J) -> Result<J, String> {
    match x {
        J::Obj(pairs) => {
            if x.get("op").and_then(|o| o.as_str()) == Some("value") {
                let v = x.get("value").ok_or("a value node holds its value")?;
                return Ok(obj(vec![("op", J::s("value")), ("value", value(v)?)]));
            }
            if x.has("unit") && !x.has("op") && !x.has("bind") {
                return Ok(obj(vec![("unit", powers(x.get("unit").unwrap())?)]));
            }
            let mut out = Vec::new();
            for (k, v) in pairs {
                out.push((k.clone(), meaning(v)?));
            }
            Ok(J::Obj(out))
        }
        J::Arr(a) => Ok(J::Arr(a.iter().map(meaning).collect::<Result<_, _>>()?)),
        other => Ok(other.clone()),
    }
}

// --- Reading a document into a module ------------------------------------------

fn text_of(x: Option<&J>) -> Option<String> {
    x.and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn value_type(x: &J) -> Result<ValueType, String> {
    let mut quantity = Vec::new();
    if let Some(q) = x.get("quantity") {
        for (k, v) in q.as_obj().ok_or("a quantity is an object")? {
            let p: i64 = v.as_str().ok_or("a power is a text")?.parse().map_err(|_| "a power")?;
            if p != 0 {
                quantity.push((k.clone(), p));
            }
        }
        quantity.sort();
    }
    Ok(ValueType {
        type_name: text_of(x.get("type")).ok_or("a value type names its type")?,
        to: text_of(x.get("to")),
        quantity,
        direction: text_of(x.get("direction")),
        many: x.get("many").map(|m| m.is_true()).unwrap_or(false),
    })
}

const TEXT_PARTS: [&str; 5] = ["label", "definition", "includes", "excludes", "note"];

fn empty_item(name: &str, kind: Kind, card: &J) -> Item {
    Item {
        name: name.to_string(),
        kind,
        texts: Vec::new(),
        bridges: Vec::new(),
        parent: None,
        value_type: None,
        personal: None,
        list_kind: None,
        own_choices: Vec::new(),
        list: None,
        formula: None,
        concept: None,
        parameters: Vec::new(),
        result: None,
        open: None,
        to: None,
        message: Vec::new(),
        card: card.clone(),
    }
}

pub fn read_module(doc: &J) -> Result<Module, String> {
    crate::standard::calls_complete(doc)?;
    let address = text_of(doc.get("module")).ok_or("a document names its module")?;
    let version = text_of(doc.get("version")).ok_or("a document names its version")?;
    let mut m = Module {
        address,
        version,
        uses: Vec::new(),
        content: Vec::new(),
        index: BTreeMap::new(),
        applies_to: Vec::new(),
    };
    if let Some(u) = doc.get("uses") {
        for (k, v) in u.as_obj().ok_or("uses is an object")? {
            m.uses.push((k.clone(), v.as_str().ok_or("a version is a text")?.to_string()));
        }
    }
    let mut add = |m: &mut Module, item: Item| -> Result<(), String> {
        if m.index.contains_key(&item.name) {
            return Err(format!("name {:?} is already used in {} (ADDRESS-3)", item.name, m.address));
        }
        m.index.insert(item.name.clone(), m.content.len());
        m.content.push(item);
        Ok(())
    };
    if let Some(content) = doc.get("content") {
        for (name, card) in content.as_obj().ok_or("content is an object")? {
            let form = text_of(card.get("form")).ok_or("a card names its form")?;
            let kind = match form.as_str() {
                "concept" => Kind::Concept,
                "property" => Kind::Property,
                "choice_list" => Kind::ChoiceList,
                "choice" => Kind::Choice,
                "computed" | "helper" | "constraint" | "contribution" => Kind::Rule(form.clone()),
                "example" => Kind::Example,
                other => Kind::System(other.to_string()),
            };
            let mut it = empty_item(name, kind.clone(), card);
            for part in TEXT_PARTS {
                if let Some(v) = card.get(part) {
                    it.texts.push((part.to_string(), v.clone()));
                }
            }
            if let Some(b) = card.get("bridges") {
                for x in b.as_arr().ok_or("bridges are a list")? {
                    it.bridges.push((
                        text_of(x.get("relation")).ok_or("a bridge names its relation")?,
                        text_of(x.get("target")).ok_or("a bridge names its target")?,
                    ));
                }
            }
            match &kind {
                Kind::Concept => it.parent = text_of(card.get("parent")),
                Kind::Property => {
                    it.value_type = Some(value_type(card.get("type").ok_or("a property names its type")?)?);
                    it.personal = match card.get("personal") {
                        Some(J::Bool(b)) => Some(*b),
                        _ => None,
                    };
                }
                Kind::ChoiceList => {
                    it.list_kind = Some(text_of(card.get("kind")).unwrap_or_else(|| "closed".into()));
                    if let Some(c) = card.get("choices") {
                        for x in c.as_arr().ok_or("choices are a list")? {
                            it.own_choices.push(x.as_str().ok_or("a choice is a name")?.to_string());
                        }
                    }
                }
                Kind::Choice => {
                    it.list = text_of(card.get("list"));
                    if it.list.is_none() {
                        return Err(format!("{name}: a choice names the list it is added to"));
                    }
                }
                Kind::Rule(_) => {
                    it.formula = Some(meaning(card.get("formula").ok_or("a rule has its formula")?)?);
                    it.concept = text_of(card.get("concept"));
                    if let Some(p) = card.get("parameters") {
                        for x in p.as_arr().ok_or("parameters are a list")? {
                            it.parameters.push(x.as_str().ok_or("a parameter is a name")?.to_string());
                        }
                    }
                    if let Some(r) = card.get("result") {
                        it.result = Some(value_type(r)?);
                    }
                    it.open = match card.get("open") {
                        Some(J::Bool(b)) => Some(*b),
                        _ => None,
                    };
                    if let Some(t) = card.get("to") {
                        it.to = Some((
                            text_of(t.get("concept")).ok_or("to names a concept")?,
                            text_of(t.get("property")).ok_or("to names a property")?,
                        ));
                    }
                    if let Some(msg) = card.get("message") {
                        for (k, v) in msg.as_obj().ok_or("a message is an object")? {
                            it.message.push((k.clone(), v.as_str().ok_or("a message is a text")?.to_string()));
                        }
                    }
                    // Complete, as the standard reads a rule (appendix A §2.8, CALC-4).
                    let complete = match form.as_str() {
                        "computed" => it.result.is_some() && it.concept.is_some() && it.open.is_some(),
                        "helper" => it.result.is_some(),
                        "constraint" => it.concept.is_some(),
                        _ => it.to.is_some(),
                    };
                    if !complete && !crate::json::fault(11) {
                        return Err(format!("{name}: a {form} not complete (CALC-4, appendix A §2.8)"));
                    }
                }
                _ => {}
            }
            let list_choices: Vec<String> = it.own_choices.clone();
            let list_name = it.name.clone();
            let is_list = kind == Kind::ChoiceList;
            add(&mut m, it)?;
            if is_list {
                // Every choice of a list is content of its module (as the reader adds it).
                for c in list_choices {
                    let mut ci = empty_item(&c, Kind::Choice, &J::Null);
                    ci.list = Some(list_name.clone());
                    add(&mut m, ci)?;
                }
            }
        }
    }
    if let Some(a) = doc.get("applies_to") {
        for (concept, props) in a.as_obj().ok_or("applies_to is an object")? {
            let mut properties = Vec::new();
            for (p, flags) in props.as_obj().ok_or("applies_to of a concept is an object")? {
                properties.push((p.clone(), flags.get("required").map(|r| r.is_true()).unwrap_or(false)));
            }
            m.applies_to.push(AppliesTo { concept: concept.clone(), properties });
        }
    }
    Ok(m)
}

pub fn value_type_json(t: &ValueType, to: Option<String>) -> J {
    let mut parts = vec![("type", J::s(&t.type_name))];
    if let Some(to) = to {
        parts.push(("to", J::s(&to)));
    }
    if !t.quantity.is_empty() {
        parts.push((
            "quantity",
            J::Obj(t.quantity.iter().map(|(k, p)| (k.clone(), J::s(&p.to_string()))).collect()),
        ));
    }
    if let Some(d) = &t.direction {
        parts.push(("direction", J::s(d)));
    }
    if t.many {
        parts.push(("many", J::Bool(true)));
    }
    obj(parts)
}

#[allow(dead_code)]
pub fn is_whole(x: &BigRational) -> bool {
    x.denom().is_one() && !x.is_negative() && !x.is_zero()
}

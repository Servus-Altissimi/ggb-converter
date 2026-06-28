//! Puts a construction in an order GeoGebra can build.
//!
//! GeoGebra creates objects top to bottom, and an `<element>` only styles an object that exists. So
//! free objects, expressions and commands are sorted by what they refer to, and the styling of an
//! object follows whatever creates it.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::xml::items;

/// Something that creates one or more objects.
struct Def<'a> {
    tag: &'static str,
    value: &'a Value,
    creates: Vec<&'a str>,
    /// The formulas that may mention other objects.
    formulas: Vec<&'a str>,
}

pub fn ordered(node: &Map<String, Value>) -> Vec<(&str, &Value)> {
    let list = |tag: &str| node.get(tag).map_or(&[][..], items);
    let expressions = list("expression").iter().map(|e| Def {
        tag: "expression",
        value: e,
        creates: vec![text(e, "@label")],
        formulas: vec![text(e, "@exp")],
    });
    let commands = list("command").iter().map(|c| Def {
        tag: "command",
        value: c,
        creates: ["output", "o"].iter().flat_map(|key| args(c, key)).filter(|label| !label.is_empty()).collect(),
        formulas: args(c, "input"),
    });
    let derived: Vec<Def> = expressions.chain(commands).collect();
    let created: HashSet<&str> = derived.iter().flat_map(|d| d.creates.iter().copied()).collect();

    let mut defs = Vec::new();
    let mut styles = HashMap::new();
    for e in list("element") {
        let label = text(e, "@label");
        if created.contains(label) {
            styles.insert(label, e);
        } else {
            defs.push(Def { tag: "element", value: e, creates: vec![label], formulas: Vec::new() });
        }
    }
    defs.extend(derived);

    let mut out = Vec::new();
    for i in build_order(&defs) {
        out.push((defs[i].tag, defs[i].value));
        out.extend(defs[i].creates.iter().filter_map(|label| styles.remove(label)).map(|e| ("element", e)));
    }
    out.extend(list("cascell").iter().map(|c| ("cascell", c)));
    out
}

/// Indices with every definition after the ones it uses, otherwise as written. Cycles go last.
fn build_order(defs: &[Def]) -> Vec<usize> {
    let mut creator = HashMap::new();
    for (i, def) in defs.iter().enumerate() {
        for &label in def.creates.iter().filter(|label| !label.is_empty()) {
            creator.entry(label).or_insert(i);
        }
    }
    let needs: Vec<HashSet<usize>> = defs
        .iter()
        .enumerate()
        .map(|(i, def)| {
            let used = creator.iter().filter(|(label, _)| def.formulas.iter().any(|f| mentions(f, label)));
            used.map(|(_, &n)| n).filter(|&n| n != i).collect()
        })
        .collect();

    let mut placed = vec![false; defs.len()];
    let mut order = Vec::with_capacity(defs.len());
    while let Some(i) = (0..defs.len()).find(|&i| !placed[i] && needs[i].iter().all(|&n| placed[n])) {
        placed[i] = true;
        order.push(i);
    }
    order.extend((0..defs.len()).filter(|&i| !placed[i]));
    order
}

fn text<'a>(node: &'a Value, key: &str) -> &'a str {
    node.get(key).and_then(Value::as_str).unwrap_or("")
}

/// The attribute values of a child such as `<input a0="A" a1="B"/>`, in order.
fn args<'a>(node: &'a Value, key: &str) -> Vec<&'a str> {
    let Some(child) = node.get(key).and_then(Value::as_object) else { return Vec::new() };
    let mut attrs: Vec<(&String, &str)> =
        child.iter().filter(|(k, _)| k.starts_with('@')).filter_map(|(k, v)| Some((k, v.as_str()?))).collect();
    attrs.sort_by_key(|(k, _)| *k);
    attrs.into_iter().map(|(_, v)| v).collect()
}

/// Whether a formula has the label as a whole name, so `A` is not found in `A'`, `A_{1}` or `AB`.
fn mentions(formula: &str, label: &str) -> bool {
    let in_name = |c: char| c.is_alphanumeric() || c == '_';
    formula.match_indices(label).any(|(at, _)| {
        let before = formula[..at].chars().next_back();
        let after = formula[at + label.len()..].chars().next();
        !before.is_some_and(in_name) && !after.is_some_and(|c| in_name(c) || c == '\'')
    })
}

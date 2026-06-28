//! XML as JSON: attributes are `@name`, text is `#text` or `#cdata`, repeated elements are arrays.

use std::slice;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use serde_json::{Map, Value, json};

use crate::construction;

/// The order in which `ggb.xsd` lists an element's children.
fn child_order(tag: &str) -> &'static [&'static str] {
    match tag {
        "geogebra" => &[
            "gui",
            "euclidianView",
            "euclidianView3D",
            "spreadsheetView",
            "algebraView",
            "keyboard",
            "kernel",
            "scripting",
            "construction",
        ],
        "gui" => &[
            "window",
            "perspectives",
            "settings",
            "labelingStyle",
            "mouse",
            "consProtColumns",
            "consProtocol",
            "dataAnalysis",
            "consProtNavigationBar",
            "show",
            "splitDivider",
            "toolbar",
            "font",
            "menuFont",
            "tooltipSettings",
            "graphicsSettings",
        ],
        "euclidianView" | "euclidianView3D" => &[
            "viewNumber",
            "size",
            "coordSystem",
            "evSettings",
            "bgColor",
            "axesColor",
            "gridColor",
            "lineStyle",
            "axis",
            "grid",
            "plate",
            "clipping",
            "projection",
        ],
        "kernel" => &[
            "uses3D",
            "continuous",
            "usePathAndRegionParameters",
            "decimals",
            "significantFigures",
            "angleUnit",
            "algebraStyle",
            "coordStyle",
            "startAnimation",
            "angleFromInvTrig",
            "localization",
            "casSettings",
        ],
        "perspective" => &["panes", "views", "toolbar", "show", "input", "dockBar"],
        "command" => &["input", "output", "o", "outputSizes", "casMap"],
        _ => &[],
    }
}

const ROOT_ATTRS: [&str; 5] = ["@format", "@version", "@xsi:noNamespaceSchemaLocation", "@xmlns", "@xmlns:xsi"];

/// Position in `order`, with anything unknown last.
fn rank(order: &[&str], key: &str) -> usize {
    order.iter().position(|k| *k == key).unwrap_or(usize::MAX)
}

/// A value that holds one node or a list of them, as a list.
pub fn items(value: &Value) -> &[Value] {
    match value {
        Value::Array(list) => list,
        one => slice::from_ref(one),
    }
}

pub fn parse(text: &str) -> Result<Value, String> {
    let mut reader = Reader::from_str(text);
    let mut open: Vec<(String, Map<String, Value>)> = Vec::new();
    loop {
        let (tag, node) = match reader.read_event().map_err(|e| format!("XML parse error: {e}"))? {
            Event::Start(e) => {
                open.push(element(&e));
                continue;
            }
            Event::Empty(e) => element(&e),
            Event::End(_) => match open.pop() {
                Some(done) => done,
                None => continue,
            },
            Event::Text(e) => {
                let text = e.unescape().unwrap_or_default();
                if let Some((_, node)) = open.last_mut()
                    && !text.trim().is_empty()
                {
                    node.insert("#text".into(), text.trim().into());
                }
                continue;
            }
            Event::CData(e) => {
                if let Some((_, node)) = open.last_mut() {
                    node.insert("#cdata".into(), string(&e).into());
                }
                continue;
            }
            Event::Eof => open.pop().ok_or("Empty or invalid XML")?,
            _ => continue,
        };
        match open.last_mut() {
            Some((_, parent)) => add_child(parent, tag, Value::Object(node)),
            None => return Ok(json!({ tag: node })),
        }
    }
}

fn element(e: &BytesStart) -> (String, Map<String, Value>) {
    let attrs = e.attributes().flatten().map(|a| {
        let value = a.unescape_value().unwrap_or_default().into_owned();
        (format!("@{}", string(a.key.as_ref())), Value::String(value))
    });
    (string(e.local_name().as_ref()), attrs.collect())
}

fn add_child(parent: &mut Map<String, Value>, tag: String, child: Value) {
    match parent.get_mut(&tag) {
        Some(Value::Array(list)) => list.push(child),
        Some(one) => *one = json!([one.take(), child]),
        None => {
            parent.insert(tag, child);
        }
    }
}

fn string(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub fn write(value: &Value) -> Result<String, String> {
    let root = value.as_object().ok_or("Expected JSON object for XML root")?;
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    for (tag, node) in root {
        write_node(&mut out, tag, node, 0);
    }
    Ok(out)
}

fn write_node(out: &mut String, tag: &str, value: &Value, depth: usize) {
    let pad = "  ".repeat(depth);
    let node = match value {
        Value::Object(node) => node,
        Value::Array(list) => {
            for item in list {
                write_node(out, tag, item, depth);
            }
            return;
        }
        scalar => {
            *out += &match text_of(scalar) {
                text if text.is_empty() => format!("{pad}<{tag}/>\n"),
                text => format!("{pad}<{tag}>{}</{tag}>\n", escape(&text)),
            };
            return;
        }
    };

    *out += &format!("{pad}<{tag}{}", attributes(tag, node));
    let children = children(tag, node);
    if let Some(cdata) = node.get("#cdata").and_then(Value::as_str) {
        *out += &format!("><![CDATA[{cdata}]]></{tag}>\n");
    } else if !children.is_empty() {
        *out += ">\n";
        for (tag, child) in children {
            write_node(out, tag, child, depth + 1);
        }
        *out += &format!("{pad}</{tag}>\n");
    } else if let Some(text) = node.get("#text").and_then(Value::as_str) {
        *out += &format!(">{}</{tag}>\n", escape(text));
    } else {
        *out += "/>\n";
    }
}

fn attributes(tag: &str, node: &Map<String, Value>) -> String {
    let order: &[&str] = if tag == "geogebra" { &ROOT_ATTRS } else { &[] };
    let mut attrs: Vec<(&String, &Value)> = node.iter().filter(|(key, _)| key.starts_with('@')).collect();
    if order.is_empty() {
        attrs.sort_by_key(|(key, _)| *key);
    } else {
        attrs.sort_by_key(|(key, _)| rank(order, key));
    }
    attrs.iter().map(|(key, v)| format!(" {}=\"{}\"", &key[1..], escape_attr(&text_of(v)))).collect()
}

fn children<'a>(tag: &str, node: &'a Map<String, Value>) -> Vec<(&'a str, &'a Value)> {
    if tag == "construction" {
        return construction::ordered(node);
    }
    let order = child_order(tag);
    let mut keys: Vec<&str> = node.keys().map(String::as_str).filter(|k| !k.starts_with(['@', '#'])).collect();
    keys.sort_by_key(|k| (rank(order, k), *k));
    keys.into_iter().flat_map(|k| items(&node[k]).iter().map(move |v| (k, v))).collect()
}

fn text_of(scalar: &Value) -> String {
    match scalar {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn escape_attr(text: &str) -> String {
    // a reader turns a raw line break in an attribute into a space
    escape(text).replace('"', "&quot;").replace('\n', "&#10;").replace('\r', "&#13;").replace('\t', "&#9;")
}

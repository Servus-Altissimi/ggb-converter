//! Fills in what GeoGebra needs and hand-written JSON tends to leave out.

use serde_json::{Map, Value, json};

const FORMAT: &str = "5.0";
const VERSION: &str = "5.0.498.0";
const SCHEMA: &str = "http://www.geogebra.org/ggb.xsd";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The toolbar GeoGebra 5 shows by default.
const TOOLBAR: &str = "0 39 59 | 1 501 67 , 5 19 , 72 75 76 | 2 15 45 18 65 7 37 | 4 3 8 9 10 , 27 6 , 33 | \
    17 16 54 11 12 | 22 23 24 , 55 56 57 , 58 , 25 52 49 51 | 14 68 | 30 29 | 53";

/// An empty but valid `geogebra.xml`.
pub fn minimal() -> Value {
    let mut main = json!({ "geogebra": {} });
    complete(&mut main, &mut Vec::new());
    main
}

/// Add the missing parts of `geogebra.xml`, with a message in `log` for each.
pub fn complete(main: &mut Value, log: &mut Vec<String>) {
    let Some(files) = main.as_object_mut() else { return };
    let Some(root) = files.get_mut("geogebra") else {
        log.push("No <geogebra> root found, nothing repaired".into());
        return;
    };
    let Some(root) = root.as_object_mut() else { return };

    let mut parts = Filler { path: "", node: root, log };
    parts.add("@format", json!(FORMAT));
    parts.add("@version", json!(VERSION));
    parts.add("@xsi:noNamespaceSchemaLocation", json!(SCHEMA));
    parts.add("@xmlns", json!(""));
    parts.add("@xmlns:xsi", json!(XSI));
    parts.add("gui", gui());
    parts.add("kernel", filled(json!({ "continuous": { "@val": "false" } }), complete_kernel));
    parts.add("euclidianView", filled(json!({}), complete_view));
    parts.add("construction", json!({}));

    for kernel in nodes(root.get_mut("kernel")) {
        complete_kernel(kernel, log);
    }
    for view in nodes(root.get_mut("euclidianView")) {
        complete_view(view, log);
    }
    for construction in nodes(root.get_mut("construction")) {
        complete_construction(construction, log);
    }
}

struct Filler<'a> {
    path: &'a str,
    node: &'a mut Map<String, Value>,
    log: &'a mut Vec<String>,
}

impl Filler<'_> {
    fn add(&mut self, key: &str, value: Value) {
        if !self.node.contains_key(key) {
            self.node.insert(key.into(), value);
            self.log.push(format!("Added {}{key}", self.path));
        }
    }
}

fn filled(mut node: Value, complete: fn(&mut Map<String, Value>, &mut Vec<String>)) -> Value {
    if let Some(node) = node.as_object_mut() {
        complete(node, &mut Vec::new());
    }
    node
}

/// The objects in a value that holds one node, a list of them, or nothing.
fn nodes(value: Option<&mut Value>) -> Vec<&mut Map<String, Value>> {
    match value {
        Some(Value::Array(list)) => list.iter_mut().filter_map(Value::as_object_mut).collect(),
        Some(Value::Object(node)) => vec![node],
        _ => Vec::new(),
    }
}

fn complete_kernel(node: &mut Map<String, Value>, log: &mut Vec<String>) {
    let mut kernel = Filler { path: "kernel/", node, log };
    kernel.add("decimals", json!({ "@val": "4" }));
    kernel.add("angleUnit", json!({ "@val": "degree" }));
    kernel.add("coordStyle", json!({ "@val": "0" }));
}

fn complete_view(node: &mut Map<String, Value>, log: &mut Vec<String>) {
    let mut view = Filler { path: "euclidianView/", node, log };
    view.add(
        "coordSystem",
        json!({ "@xZero": "215.0", "@yZero": "315.0", "@scale": "50.0", "@xscale": "50.0", "@yscale": "50.0" }),
    );
    view.add(
        "evSettings",
        json!({ "@axes": "true", "@grid": "false", "@gridIsBold": "false", "@pointCapturing": "3", "@rightAngleStyle": "1" }),
    );
    view.add("bgColor", json!({ "@r": "255", "@g": "255", "@b": "255" }));
    view.add("axesColor", json!({ "@r": "0", "@g": "0", "@b": "0" }));
    view.add("gridColor", json!({ "@r": "192", "@g": "192", "@b": "192" }));
    view.add("lineStyle", json!({ "@axes": "1", "@grid": "10" }));
    view.add("axis", json!([axis("0"), axis("1")]));

    // GeoGebra wants both axes
    if let Some(one @ Value::Object(_)) = node.get_mut("axis") {
        let is_y = one.get("@id").and_then(Value::as_str).is_some_and(|id| id != "0");
        let given = one.take();
        *one = if is_y { json!([axis("0"), given]) } else { json!([given, axis("1")]) };
        log.push("Added the other euclidianView/axis".into());
    }
}

fn complete_construction(node: &mut Map<String, Value>, log: &mut Vec<String>) {
    for command in nodes(node.get_mut("command")) {
        let name = command.get("@name").and_then(Value::as_str).unwrap_or("?").to_owned();
        let has_output = command.contains_key("output") || command.contains_key("o");
        let path = format!("{name}/");
        let mut command = Filler { path: &path, node: command, log };
        command.add("input", json!({}));
        if !has_output {
            command.add("output", json!({}));
        }
    }
    for element in nodes(node.get_mut("element")) {
        element.entry("show").or_insert_with(|| json!({ "@object": "true", "@label": "true" }));
        element.entry("objColor").or_insert_with(|| json!({ "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" }));
    }
}

fn axis(id: &str) -> Value {
    json!({ "@id": id, "@show": "true", "@label": "", "@unitLabel": "", "@tickStyle": "1", "@showNumbers": "true" })
}

/// A window with only the graphics view open.
fn gui() -> Value {
    json!({
        "window": { "@width": "1024", "@height": "768" },
        "settings": { "@ignoreDocument": "false", "@showTitleBar": "true", "@allowStyleBar": "false" },
        "labelingStyle": { "@val": "1" },
        "mouse": { "@reverseWheel": "false" },
        "graphicsSettings": { "@javaLatexFonts": "false" },
        "perspectives": { "perspective": {
            "@id": "1",
            "panes": { "pane": { "@location": "1", "@divider": "0.5", "@orientation": "1" } },
            "views": { "view": [
                { "@id": "1", "@visible": "true", "@inframe": "false", "@stylebar": "false", "@location": "1", "@size": "500" },
                { "@id": "2", "@visible": "false", "@inframe": "false", "@stylebar": "false", "@location": "3", "@size": "150" }
            ] },
            "toolbar": { "@show": "true", "@items": TOOLBAR },
            "show": { "@axes": "true", "@grid": "false" },
            "input": { "@show": "true", "@cmd": "false", "@top": "algebra" },
            "dockBar": { "@show": "true", "@east": "true" }
        } }
    })
}

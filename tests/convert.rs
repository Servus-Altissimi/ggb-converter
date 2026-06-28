use ggb_converter::{ggb_to_json, json_to_ggb};
use serde_json::{Value, json};

fn build(construction: &Value) -> Vec<u8> {
    let text = json!({ "geogebra.xml": { "geogebra": { "construction": construction } } }).to_string();
    json_to_ggb(&text).unwrap().0
}

fn xml(construction: &Value) -> String {
    let ggb = build(construction);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(ggb)).unwrap();
    std::io::read_to_string(zip.by_name("geogebra.xml").unwrap()).unwrap()
}

fn position(xml: &str, part: &str) -> usize {
    xml.find(part).unwrap_or_else(|| panic!("{part} missing in {xml}"))
}

#[test]
fn survives_round_trip() {
    let construction = json!({
        "element": [{ "@type": "point", "@label": "A", "coords": { "@x": "1.0", "@y": "2.0", "@z": "1.0" } }],
        "command": [{ "@name": "Midpoint", "input": { "@a0": "A", "@a1": "(3, 4)" }, "output": { "@a0": "M" } }]
    });
    let (first, meta) = ggb_to_json(&build(&construction)).unwrap();
    assert_eq!(meta.elements, 1);
    let (ggb, repairs) = json_to_ggb(&first).unwrap();
    assert!(repairs.is_empty(), "{repairs:?}");
    assert_eq!(ggb_to_json(&ggb).unwrap().0, first);
}

#[test]
fn fills_in_an_empty_object() {
    let (ggb, repairs) = json_to_ggb("{}").unwrap();
    let main: Value = serde_json::from_str(&ggb_to_json(&ggb).unwrap().0).unwrap();
    assert!(!repairs.is_empty());
    assert_eq!(main.pointer("/geogebra.xml/geogebra/euclidianView/axis").unwrap().as_array().unwrap().len(), 2);
    assert_eq!(main.pointer("/geogebra.xml/geogebra/kernel/angleUnit/@val").unwrap(), "degree");
    assert!(main.get("geogebra_thumbnail.png").is_some());
}

#[test]
fn styles_follow_their_command() {
    let xml = xml(&json!({
        "element": [{ "@label": "M", "@type": "point" }, { "@label": "A", "@type": "point" }],
        "command": { "@name": "Midpoint", "input": { "@a0": "A", "@a1": "B" }, "output": { "@a0": "M" } }
    }));
    assert!(position(&xml, r#"label="A""#) < position(&xml, "<command"));
    assert!(position(&xml, "<command") < position(&xml, r#"label="M""#));
}

#[test]
fn rejects_other_input() {
    assert!(ggb_to_json(b"not a zip").is_err());
    assert!(json_to_ggb("[]").is_err());
    assert!(json_to_ggb("{").is_err());
}

#[test]
fn keeps_numbers_and_bools() {
    let xml =
        xml(&json!({ "element": { "@label": "A", "coords": { "@x": 1, "@y": 2.5 }, "fixed": { "@val": true } } }));
    assert!(xml.contains(r#"<coords x="1" y="2.5"/>"#), "{xml}");
    assert!(xml.contains(r#"<fixed val="true"/>"#), "{xml}");
}

#[test]
fn keeps_line_breaks_in_scripts() {
    let xml = xml(&json!({ "element": { "@label": "b", "ggbscript": { "@val": "SetValue(a, 1)\nZoomIn(2)" } } }));
    assert!(xml.contains("SetValue(a, 1)&#10;ZoomIn(2)"), "{xml}");
}

#[test]
fn orders_by_any_label() {
    for label in ["A'", "α", "r_{1}", "M"] {
        let xml = xml(&json!({
            "expression": { "@label": "g", "@exp": format!("2 x({label})") },
            "command": { "@name": "Rotate", "input": { "@a0": "(1, 0)", "@a1": "90°" }, "output": { "@a0": label } }
        }));
        assert!(position(&xml, "<command") < position(&xml, "<expression"), "{label}: {xml}");
    }
}

#[test]
fn longer_label_is_another_object() {
    let xml = xml(&json!({
        "expression": [{ "@label": "g", "@exp": "x(A')" }, { "@label": "h", "@exp": "r_{1} + 1" }],
        "command": [
            { "@name": "Point", "input": { "@a0": "g" }, "output": { "@a0": "A" } },
            { "@name": "Length", "input": { "@a0": "h" }, "output": { "@a0": "r" } }
        ]
    }));
    assert!(position(&xml, r#"label="g""#) < position(&xml, "<command"));
    assert!(position(&xml, r#"label="h""#) < position(&xml, "<command"));
}

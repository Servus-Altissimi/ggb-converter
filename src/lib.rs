//! Converts GeoGebra `.ggb` files to JSON and back.
//!
//! A `.ggb` file is a ZIP archive. In JSON it is one object with a key per file: XML files become
//! nested objects, anything else is kept as base64.

mod construction;
mod repair;
mod xml;

use std::collections::HashSet;
use std::io::{Cursor, Read, Seek, Write};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Map, Value, json};
use zip::write::FileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const MAIN: &str = "geogebra.xml";
const THUMBNAIL: &str = "geogebra_thumbnail.png";

/// Written first and in this order; the Android app needs `geogebra.xml` to be the first entry.
const FIRST: [&str; 5] = [MAIN, "geogebra_defaults2d.xml", "geogebra_defaults3d.xml", "geogebra_macro.xml", THUMBNAIL];

/// A 1x1 white PNG.
const BLANK_PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVQI12P4z8AAAAACAAHiIbwzAAAAAElFTkSuQmCC";

#[derive(Clone, Default)]
pub struct GgbMeta {
    pub xml_files: usize,
    pub bin_files: usize,
    pub elements: usize,
}

/// Turn the bytes of a `.ggb` file into pretty-printed JSON.
pub fn ggb_to_json(data: &[u8]) -> Result<(String, GgbMeta), String> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|e| format!("Not a valid .ggb (expected ZIP): {e}"))?;
    let mut root = Map::new();
    let mut meta = GgbMeta::default();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().to_owned();
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if has_ext(&name, ".xml") {
            let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
            let value = xml::parse(&text)?;
            if name == MAIN {
                meta.elements = count_elements(&value);
            }
            root.insert(name, value);
            meta.xml_files += 1;
        } else {
            root.insert(name, binary(STANDARD.encode(bytes)));
            meta.bin_files += 1;
        }
    }
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
    Ok((text, meta))
}

/// Turn JSON into the bytes of a `.ggb` file, with a message for every missing part it filled in.
pub fn json_to_ggb(text: &str) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut root: Value = serde_json::from_str(text).map_err(|e| format!("Invalid JSON: {e}"))?;
    let files = root.as_object_mut().ok_or("Root must be a JSON object")?;
    let mut repairs = Vec::new();

    if let Some(main) = files.get_mut(MAIN) {
        repair::complete(main, &mut repairs);
    } else {
        files.insert(MAIN.into(), repair::minimal());
        repairs.push("Created minimal geogebra.xml (was absent)".into());
    }
    if !files.contains_key(THUMBNAIL) {
        files.insert(THUMBNAIL.into(), binary(BLANK_PNG.into()));
        repairs.push("Added a blank thumbnail".into());
    }

    let first: HashSet<&str> = FIRST.into();
    let mut rest: Vec<&str> = files.keys().map(String::as_str).filter(|name| !first.contains(name)).collect();
    rest.sort_unstable();

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for name in FIRST.into_iter().chain(rest) {
        if let Some(content) = files.get(name) {
            add_file(&mut zip, name, content)?;
        }
    }
    let done = zip.finish().map_err(|e| e.to_string())?;
    Ok((done.into_inner(), repairs))
}

fn add_file<W: Write + Seek>(zip: &mut ZipWriter<W>, name: &str, content: &Value) -> Result<(), String> {
    let bytes = if has_ext(name, ".xml") {
        xml::write(content)?.into_bytes()
    } else if content.get("_binary") == Some(&Value::Bool(true)) {
        let text = content.get("_base64").and_then(Value::as_str).ok_or("Missing _base64 in binary entry")?;
        STANDARD.decode(text).map_err(|e| e.to_string())?
    } else {
        return Ok(());
    };
    // a PNG is compressed already
    let method = if has_ext(name, ".png") { CompressionMethod::Stored } else { CompressionMethod::Deflated };
    zip.start_file(name, FileOptions::default().compression_method(method)).map_err(|e| e.to_string())?;
    zip.write_all(&bytes).map_err(|e| e.to_string())
}

fn has_ext(name: &str, ext: &str) -> bool {
    name.to_ascii_lowercase().ends_with(ext)
}

fn binary(base64: String) -> Value {
    json!({ "_binary": true, "_base64": base64 })
}

fn count_elements(main: &Value) -> usize {
    main.pointer("/geogebra/construction/element").map_or(0, |v| xml::items(v).len())
}

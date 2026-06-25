use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;

use ggb_converter::{ggb_to_json, json_to_ggb};

const USAGE: &str = "\
Convert GeoGebra files to JSON and back.

usage:
  ggb-cli INPUT [OUTPUT]              direction from the extension of INPUT
  ggb-cli json2ggb IN.json [OUT.ggb]
  ggb-cli ggb2json IN.ggb [OUT.json]

- reads stdin or writes stdout. Without OUTPUT, the input's name gets the other extension.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        eprint!("{USAGE}");
        return Ok(());
    }

    let (dir, rest): (Option<Dir>, &[String]) = match args[0].as_str() {
        "json2ggb" => (Some(Dir::JsonToGgb), &args[1..]),
        "ggb2json" => (Some(Dir::GgbToJson), &args[1..]),
        _ => (None, args),
    };

    let input = rest.first().ok_or("missing <input> path")?;
    let dir = match dir {
        Some(d) => d,
        None => infer_dir(input)?,
    };
    let output = rest.get(1).cloned().unwrap_or_else(|| default_output(input, dir));

    let bytes = read_input(input)?;

    match dir {
        Dir::GgbToJson => {
            let (json, meta) = ggb_to_json(&bytes)?;
            write_output(&output, json.as_bytes())?;
            eprintln!(
                "wrote {output}: {} XML files, {} other files, {} elements",
                meta.xml_files, meta.bin_files, meta.elements
            );
        }
        Dir::JsonToGgb => {
            let json = String::from_utf8(bytes).map_err(|e| format!("input is not UTF-8: {e}"))?;
            let (ggb, repairs) = json_to_ggb(&json)?;
            write_output(&output, &ggb)?;
            eprintln!("wrote {output}: {} bytes", ggb.len());
            for repair in &repairs {
                eprintln!("  {repair}");
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Dir {
    GgbToJson,
    JsonToGgb,
}

fn infer_dir(input: &str) -> Result<Dir, String> {
    match ext(input).as_deref() {
        Some("json") => Ok(Dir::JsonToGgb),
        Some("ggb") | Some("zip") => Ok(Dir::GgbToJson),
        _ => Err(format!("cannot infer direction from '{input}'; pass a subcommand (json2ggb|ggb2json)")),
    }
}

fn default_output(input: &str, dir: Dir) -> String {
    if input == "-" {
        return "-".into();
    }
    let stem = input.strip_suffix(&format!(".{}", ext(input).unwrap_or_default())).unwrap_or(input);
    match dir {
        Dir::GgbToJson => format!("{stem}.json"),
        Dir::JsonToGgb => format!("{stem}.ggb"),
    }
}

fn ext(path: &str) -> Option<String> {
    Path::new(path).extension().map(|e| e.to_string_lossy().to_ascii_lowercase())
}

fn read_input(path: &str) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut buf = Vec::new();
        std::io::stdin().read_to_end(&mut buf).map_err(|e| format!("reading stdin: {e}"))?;
        Ok(buf)
    } else {
        std::fs::read(path).map_err(|e| format!("reading {path}: {e}"))
    }
}

fn write_output(path: &str, data: &[u8]) -> Result<(), String> {
    if path == "-" {
        std::io::stdout().write_all(data).map_err(|e| format!("writing stdout: {e}"))
    } else {
        std::fs::write(path, data).map_err(|e| format!("writing {path}: {e}"))
    }
}

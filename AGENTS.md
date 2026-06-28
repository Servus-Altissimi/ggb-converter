# Notes for agents

To write a GeoGebra file, read `docs/llm.md` and look things up in
`docs/format.md`. The rest of this file is for changing the converter.

- `src/lib.rs` handles the ZIP, `src/xml.rs` turns XML into JSON and back,
  `src/repair.rs` fills in what is missing, `src/construction.rs` sorts objects by
  what they depend on.
- `src/bin/ggb-cli.rs` is the command line, `src/main.rs` the web page behind the
  `gui` feature. The library must build without that feature.
- A file from GeoGebra must come back with nothing lost. Test a change on real
  `.ggb` files, there and back.
- `geogebra.xml` has to be the first file in the ZIP.
- A change to the format also changes `docs/format.md`.

Before you are done:

```sh
cargo fmt --check
cargo clippy --no-default-features --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown --bin ggb-converter -- -D warnings
cargo test --no-default-features
```

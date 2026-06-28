# ggb-converter

Turns [GeoGebra](https://www.geogebra.org) files into JSON you can read and edit, and back into a `.ggb` that GeoGebra opens.

A `.ggb` is a ZIP with XML inside, which is a pain to change by hand and worse to generate. As JSON you can diff two versions, change a hundred points with a script, or have a language model draw the graph for you: give it [`docs/llm.md`](docs/llm.md) and convert what it writes.

## Install

```sh
cargo install --git https://github.com/Servus-Altissimi/ggb-converter --no-default-features
```

## Usage

```sh
ggb-cli graph.ggb                  # writes graph.json
ggb-cli graph.json                 # writes graph.ggb
ggb-cli graph.json other.ggb
cat graph.json | ggb-cli json2ggb - graph.ggb
```

You only have to write the construction. This is a whole file:

```json
{
  "geogebra.xml": { "geogebra": { "construction": {
    "element": [
      { "@type": "point", "@label": "A", "coords": { "@x": 0, "@y": 0, "@z": 1 } },
      { "@type": "point", "@label": "B", "coords": { "@x": 4, "@y": 3, "@z": 1 } }
    ],
    "command": { "@name": "Midpoint", "input": { "@a0": "A", "@a1": "B" }, "output": { "@a0": "M" } }
  } } }
}
```

The converter adds the window, the axes, colours and everything else GeoGebra wants, and lists what it added. It also sorts the construction, because GeoGebra only accepts an object after the ones it depends on.

[`docs/format.md`](docs/format.md) describes the format, with the common objects and commands.

## Web page

The same converter runs in the browser, and your files never leave it. With the [Dioxus](https://dioxuslabs.com) CLI:

```sh
dx serve
```

## As a library

```rust
let (json, meta) = ggb_converter::ggb_to_json(&std::fs::read("graph.ggb")?)?;
let (ggb, added) = ggb_converter::json_to_ggb(&json)?;
```

Turn off the default features to leave out the web page.

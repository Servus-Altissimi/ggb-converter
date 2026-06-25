# Instructions: Writing Clean & Consistent GeoGebra JSON

You output a single JSON object that the `ggb-converter` turns into a `.ggb` file.
The JSON mirrors GeoGebra's `geogebra.xml` using these encoding rules:

- `"@name"` → an XML **attribute** (`@`-prefixed key).
- A nested object key → a **child element**.
- An **array** → a repeated element (multiple `<command>` / `<element>`).

The converter is forgiving: it auto-creates a missing `geogebra.xml`, injects a
thumbnail, repairs `<command>` input/output, and ensures every `<element>` has
`show` + `objColor`. So omit boilerplate — only emit what carries meaning.

## 1. Top-level skeleton

```json
{
  "geogebra.xml": {
    "geogebra": {
      "@app": "suite",
      "@subApp": "graphing",
      "@format": "5.0",
      "construction": {
        "command": [ ... ],
        "element": [ ... ]
      }
    }
  }
}
```

Only `geogebra.xml.geogebra.construction` is essential. `command` and `element`
may each be a single object or an array.

## 2. Two halves of a construction

### `command[]` — derived objects (the recipe)
Each command names a GeoGebra command, its inputs, and the output label(s).

```json
{ "@name": "Circle",
  "input":  { "@a0": "(0, 0)", "@a1": "r_{M}" },
  "output": { "@a0": "baan_{M}" } }
```

- `input` args are positional: `@a0`, `@a1`, … Values are GeoGebra expressions
  (`"(0, 0)"`, a label `"Zon"`, a number `"r_M"`, a formula `"\"t = \" + t"`).
- `output` labels are positional too: `@a0`, `@a1`, …
- The output label of a command is the same label you style in `element[]`.

### `element[]` — free objects + ALL styling
Free objects (points, sliders, numbers) live only here. Every object that a
command produces ALSO gets an `element` entry to carry coords/color/layer/etc.

```json
{ "@label": "Zon", "@type": "point",
  "coords":   { "@x": "0", "@y": "0", "@z": "1" },
  "objColor": { "@r": "255", "@g": "204", "@b": "51", "@alpha": "0" },
  "pointSize":{ "@val": "5" },
  "show":     { "@label": "true", "@object": "true" } }
```

## 3. Naming conventions

Consistent labels keep `command` ↔ `element` references aligned.

| Object kind     | Pattern                  | Example            |
|-----------------|--------------------------|--------------------|
| Free point      | Uppercase / word         | `A`, `Zon`         |
| Derived object  | lowercase + subscript    | `baan_{M}`, `lijn_{V}` |
| Slider / number | lowercase + subscript    | `r_{M}`, `t`       |
| Text            | `tekst_{...}`            | `tekst_{t}`        |

- Subscripts use LaTeX braces in labels: `baan_{M}`, `r_{V}`.
- A label must be **unique** and must be defined before it's referenced as an input.
- Never shadow built-ins (`x`, `y`, `e`, `pi`).

## 4. Element types & their required fields

| `@type`   | Geometry field                              | Style fields commonly set        |
|-----------|---------------------------------------------|----------------------------------|
| `point`   | `coords {@x,@y,@z}` (`@z` = 1)              | `pointSize`, `pointStyle`, `objColor` |
| `numeric` | `value {@val}` + `slider {...}`             | `slider`, `animation`, `lineStyle` |
| `segment` / `line` | (derived; no coords needed)        | `lineStyle`, `objColor`          |
| `conic`   | (derived from a `Circle`/`Conic` command)   | `lineStyle`, `objColor`          |
| `text`    | `absoluteScreenLocation {@x,@y}`            | `objColor`                       |

Free points need `coords`. Sliders need `value` + `slider {@min,@max,@width,...}`.
Derived objects (segment/line/conic) need NO geometry — the command builds them;
the element only styles them.

## 5. Styling — consistent, intentional, minimal

### Color (`objColor`) — RGB 0–255, `@alpha` for fill opacity
Pick ≤4 colors, assign by **semantic role**, reuse across the whole graph.

```json
"objColor": { "@r": "31",  "@g": "119", "@b": "180", "@alpha": "0" }
```

| Role               | Suggested RGB        |
|--------------------|----------------------|
| Given / primary    | `31,119,180` (blue)  |
| Result / highlight | `214,39,40` (red)    |
| Construction aux   | `44,160,44` (green)  |
| Neutral / text     | `0,0,0` (black)      |

### Line (`lineStyle`)
```json
"lineStyle": { "@thickness": "5", "@type": "0", "@opacity": "178" }
```
- `@thickness`: primary 5, auxiliary 2–3.
- `@type`: `0` solid, `1`+ dashed → use dashed for helper/construction lines.
- `@opacity`: 0–255 (fill/stroke alpha for the line).

### Points
```json
"pointSize": { "@val": "5" }, "pointStyle": { "@val": "0" }
```
`pointStyle` `0` = filled dot. Keep all same-role points the same size.

### Sliders (CRITICAL)
A free number with a slider must be **defined by an `<expression>`**, not by a
`<value>` tag — GeoGebra ignores `<value>` on a slider numeric and defaults it to 5.

```json
"expression": [ { "@label": "n", "@exp": "137" } ],
"element":    [ { "@label": "n", "@type": "numeric",
  "slider": { "@min": "1", "@max": "200", "@width": "180",
              "@x": "560", "@y": "40", "@horizontal": "true",
              "@absoluteScreenLocation": "true", "@showAlgebra": "true" },
  "animation": { "@step": "1" } } ]   // @step on <animation> is the slider step
```
The `<expression>` sets the start value; the `<slider>` element only styles it.

### Layer (z-order) — `layer {@val}`
Back→front: fills `0`, curves/lines `1–5`, points `6–9`.
```json
"layer": { "@val": "9" }
```

### Labels (`show`, `labelMode`, `labelOffset`)
```json
"show": { "@label": "false", "@object": "true" }
"labelMode": { "@val": "0" }
```
- `show.@object` `false` hides the object itself (e.g. an invisible slider `t`).
- `show.@label` `false` hides clutter labels. Show labels only where they help.
- `labelMode`: `0` name, `1` name+value, `2` value, `3` caption.
- `labelOffset {@x,@y}` nudges a label clear of the curve.

## 6. Output rules

- Emit **one** JSON object, valid JSON (double-quoted keys, no comments, no
  trailing commas). All attribute values are **strings**, even numbers: `"5"`.
- Order `command[]` so every input label is defined (as a free element or an
  earlier command output) before use. No forward references.
- Give every command output a matching `element` entry for styling.
- Don't emit defaults the converter fills (`show`/`objColor` are auto-added, but
  emit them when you want non-default values).

## 7. Self-check before returning

- [ ] Valid JSON; every `@`-value is a quoted string?
- [ ] Each command `input` arg resolves to a defined label / literal?
- [ ] Each command `output` label has a matching `element`?
- [ ] Free points have `coords`; sliders have `value` + `slider`?
- [ ] Colors reused by role, ≤4 total?
- [ ] Auxiliary lines dashed/thin; primary solid/thick?
- [ ] Layers: fills < curves < points?
- [ ] Clutter labels hidden (`show.@label:false`); helper objects hidden where intended?
- [ ] Labels unique, no built-in shadowing?

## 8. Worked example (slider-driven orbits)

```json
{
  "geogebra.xml": {
    "geogebra": {
      "@app": "suite",
      "@subApp": "graphing",
      "@format": "5.0",
      "construction": {
        "command": [
          { "@name": "Circle",
            "input":  { "@a0": "(0, 0)", "@a1": "r_{M}" },
            "output": { "@a0": "baan_{M}" } },
          { "@name": "Segment",
            "input":  { "@a0": "Zon", "@a1": "Mercurius" },
            "output": { "@a0": "lijn_{M}" } },
          { "@name": "Text",
            "input":  { "@a0": "\"t = \" + t + \" dagen\"", "@a1": "(-1.8, 1.7)" },
            "output": { "@a0": "tekst_{t}" } }
        ],
        "element": [
          { "@label": "t", "@type": "numeric",
            "value":  { "@val": "0" },
            "slider": { "@min": "0", "@max": "730", "@width": "200",
                        "@x": "686", "@y": "255", "@horizontal": "true",
                        "@absoluteScreenLocation": "true" },
            "show":   { "@label": "true", "@object": "false" } },

          { "@label": "r_{M}", "@type": "numeric",
            "value": { "@val": "0.39" },
            "show":  { "@label": "true", "@object": "false" } },

          { "@label": "Zon", "@type": "point",
            "coords":    { "@x": "0", "@y": "0", "@z": "1" },
            "objColor":  { "@r": "255", "@g": "204", "@b": "51", "@alpha": "0" },
            "pointSize": { "@val": "5" },
            "layer":     { "@val": "9" },
            "show":      { "@label": "true", "@object": "true" } },

          { "@label": "baan_{M}", "@type": "conic",
            "lineStyle": { "@thickness": "5", "@type": "0", "@opacity": "178" },
            "objColor":  { "@r": "31", "@g": "119", "@b": "180", "@alpha": "0" },
            "layer":     { "@val": "1" },
            "show":      { "@label": "false", "@object": "true" } },

          { "@label": "lijn_{M}", "@type": "segment",
            "lineStyle": { "@thickness": "3", "@type": "1", "@opacity": "178" },
            "objColor":  { "@r": "44", "@g": "160", "@b": "44", "@alpha": "0" },
            "layer":     { "@val": "2" },
            "show":      { "@label": "false", "@object": "true" } },

          { "@label": "tekst_{t}", "@type": "text",
            "absoluteScreenLocation": { "@x": "600", "@y": "361" },
            "objColor": { "@r": "0", "@g": "0", "@b": "0", "@alpha": "0" },
            "show":     { "@label": "false", "@object": "true" } }
        ]
      }
    }
  }
}
```

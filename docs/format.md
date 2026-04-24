# Guide: Writing GeoGebra JSON

This guide describes the JSON format used to represent GeoGebra `.ggb` files. A `.ggb` file is a ZIP archive; this JSON is a flat map of every file in that archive. The converter reads and writes this format directly.

---

## 1. Top-Level Structure

The root is a JSON **object** whose keys are **filenames** inside the ZIP:

```json
{
  "geogebra.xml": { ... },
  "geogebra_defaults2d.xml": { ... },
  "geogebra_defaults3d.xml": { ... },
  "geogebra_macro.xml": { ... },
  "geogebra_thumbnail.png": {
    "_binary": true,
    "_base64": "<base64-encoded bytes>"
  }
}
```

- `geogebra.xml` holds the construction. The converter makes an empty one if it is missing.
- The thumbnail and defaults files are optional but recommended for compatibility.
- Binary files (PNG, etc.) are stored as `{ "_binary": true, "_base64": "..." }`.
- `geogebra.xml` will be written **first** in the ZIP (some GeoGebra readers require this).

---

## 2. XML ↔ JSON Encoding Rules

These rules apply to every XML file in the archive.

| XML concept | JSON encoding |
|---|---|
| Element `<foo>` with children | Object key `"foo"` → nested object |
| Attribute `attr="val"` | Key `"@attr"` → string value |
| Namespace attr `xmlns:xsi="..."` | Key `"@xmlns:xsi"` → string value |
| Self-closing `<foo val="x"/>` | `"foo": { "@val": "x" }` |
| Repeated sibling elements | Array: `"foo": [ {...}, {...} ]` |
| Single child element | Plain object: `"foo": { ... }` |
| Text content | Key `"#text"` → string |
| CDATA content | Key `"#cdata"` → string |

**Example:**
```xml
<element type="point" label="A">
  <show object="true" label="true"/>
  <objColor r="0" g="0" b="255" alpha="0.0"/>
</element>
```
becomes:
```json
{
  "@type": "point",
  "@label": "A",
  "show":     { "@object": "true", "@label": "true" },
  "objColor": { "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" }
}
```

> The converter always writes attribute values as **strings**. Plain numbers and booleans are accepted on the way back.

---

## 3. `geogebra.xml` Structure

The file wraps everything under a `"geogebra"` root key:

```json
{
  "geogebra": {
    "@format":  "5.0",
    "@version": "5.0.498.0",
    "@xsi:noNamespaceSchemaLocation": "http://www.geogebra.org/ggb.xsd",
    "@xmlns":     "",
    "@xmlns:xsi": "http://www.w3.org/2001/XMLSchema-instance",

    "gui":          { ... },
    "euclidianView": { ... },
    "kernel":       { ... },
    "construction": { ... }
  }
}
```

GeoGebra needs all four children (`gui`, `euclidianView`, `kernel`, `construction`). The converter adds the ones you leave out.

---

## 4. Required Sections

### 4.1 `kernel`

Controls calculation behaviour.

```json
"kernel": {
  "continuous":  { "@val": "false" },
  "decimals":    { "@val": "4" },
  "angleUnit":   { "@val": "degree" },
  "coordStyle":  { "@val": "0" }
}
```

| Key | Values | Meaning |
|---|---|---|
| `continuous` | `"true"` / `"false"` | Continuous mode |
| `decimals` | `"0"`–`"15"` | Decimal places shown |
| `angleUnit` | `"degree"` / `"radian"` | Angle unit |
| `coordStyle` | `"0"` (Cartesian) / `"1"` (polar) | Coordinate style |

---

### 4.2 `euclidianView`

Defines the graphics view viewport. Can be a single object (one view) or an array (multiple views).

```json
"euclidianView": {
  "coordSystem": {
    "@xZero": "215.0",
    "@yZero": "315.0",
    "@scale": "50.0",
    "@xscale": "50.0",
    "@yscale": "50.0"
  },
  "evSettings": {
    "@axes": "true",
    "@grid": "false",
    "@gridIsBold": "false",
    "@pointCapturing": "3",
    "@rightAngleStyle": "1"
  },
  "bgColor":   { "@r": "255", "@g": "255", "@b": "255" },
  "axesColor": { "@r": "0",   "@g": "0",   "@b": "0"   },
  "gridColor": { "@r": "192", "@g": "192", "@b": "192" },
  "lineStyle": { "@axes": "1", "@grid": "10" },
  "axis": [
    {
      "@id": "0",
      "@show": "true",
      "@label": "",
      "@unitLabel": "",
      "@tickStyle": "1",
      "@showNumbers": "true"
    },
    {
      "@id": "1",
      "@show": "true",
      "@label": "",
      "@unitLabel": "",
      "@tickStyle": "1",
      "@showNumbers": "true"
    }
  ]
}
```

- `coordSystem`: `xZero`/`yZero` are the pixel coordinates of the origin. `scale` is pixels per unit.
- `axis` **must** be an array of exactly two objects with `@id` `"0"` (x-axis) and `"1"` (y-axis).
- `evSettings/@pointCapturing`: `"0"`=off, `"1"`=close, `"2"`=grid, `"3"`=automatic (default).

---

### 4.3 `gui`

Describes the application window layout. A minimal valid `gui`:

```json
"gui": {
  "window": { "@width": "1024", "@height": "768" },
  "settings": {
    "@ignoreDocument": "false",
    "@showTitleBar": "true",
    "@allowStyleBar": "false"
  },
  "labelingStyle":    { "@val": "1" },
  "mouse":            { "@reverseWheel": "false" },
  "graphicsSettings": { "@javaLatexFonts": "false" },
  "perspectives": {
    "perspective": {
      "@id": "1",
      "panes": {
        "pane": { "@location": "1", "@divider": "0.5", "@orientation": "1" }
      },
      "views": {
        "view": [
          { "@id": "1", "@visible": "true",  "@inframe": "false", "@stylebar": "false", "@location": "1", "@size": "500" },
          { "@id": "2", "@visible": "false", "@inframe": "false", "@stylebar": "false", "@location": "3", "@size": "150" }
        ]
      },
      "toolbar": {
        "@show": "true",
        "@items": "0 39 59 | 1 501 67 , 5 19 , 72 75 76 | 2 15 45 18 65 7 37 | 4 3 8 9 10 , 27 6 , 33 | 17 16 54 11 12 | 22 23 24 , 55 56 57 , 58 , 25 52 49 51 | 14 68 | 30 29 | 53"
      },
      "show":    { "@axes": "true", "@grid": "false" },
      "input":   { "@show": "true", "@cmd": "false", "@top": "algebra" },
      "dockBar": { "@show": "true", "@east": "true" }
    }
  }
}
```

For most use-cases you can copy this `gui` block verbatim and only adjust `window` width/height.

---

### 4.4 `construction`

The most important section — this is where all geometric objects live.

```json
"construction": {
  "@title": "",
  "@author": "",
  "@date": "",
  "expression": [ ... ],
  "command":    [ ... ],
  "element":    [ ... ]
}
```

The order of these three does not matter: the converter sorts the construction so that every object comes after the ones it uses.

---

## 5. Construction Elements

### 5.1 `element` — Free Objects

Used for objects defined directly (not via a command), such as free points, numbers, and text.

**Minimal required sub-keys for every element:**

```json
{
  "@type":  "<type>",
  "@label": "<name>",
  "show":     { "@object": "true", "@label": "true" },
  "objColor": { "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" }
}
```

#### Common `@type` values

| `@type` | Description |
|---|---|
| `"point"` | A point |
| `"line"` | A line |
| `"segment"` | A line segment |
| `"ray"` | A ray |
| `"vector"` | A vector |
| `"conic"` | Circle, ellipse, parabola, hyperbola |
| `"function"` | A function f(x) |
| `"text"` | A text label |
| `"numeric"` | A numeric slider/value |
| `"angle"` | An angle |
| `"polygon"` | A polygon |
| `"boolean"` | A boolean value |

#### Common optional sub-keys for `element`

```json
{
  "coords":      { "@x": "1.0", "@y": "2.0", "@z": "1.0" },
  "pointSize":   { "@val": "3" },
  "pointStyle":  { "@val": "0" },
  "lineStyle":   { "@thickness": "5", "@type": "0", "@typeHidden": "1" },
  "labelOffset": { "@x": "5", "@y": "5" },
  "labelMode":   { "@val": "0" },
  "fixed":       { "@val": "false" },
  "animation":   { "@step": "0.1", "@speed": "1", "@type": "1", "@playing": "false" },
  "slider":      { "@min": "-5", "@max": "5", "@absoluteScreenLocation": "false",
                   "@width": "200", "@x": "1.0", "@y": "1.0", "@fixed": "false", "@horizontal": "true" },
  "value":       { "@val": "3.0" },
  "caption":     { "@val": "My Label" }
}
```

- `coords/@z` is always `"1.0"` for 2D points.
- `labelMode/@val`: `"0"` = name, `"1"` = name+value, `"2"` = value, `"3"` = caption.
- `pointStyle/@val`: `"0"` = dot, `"1"` = cross, `"2"` = circle, `"3"` = plus, `"4"` = filled diamond, `"5"` = empty diamond, `"6"` = triangle up, `"7"` = triangle down.

#### Complete Point Example

```json
{
  "@type": "point",
  "@label": "A",
  "show":       { "@object": "true", "@label": "true" },
  "objColor":   { "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" },
  "layer":      { "@val": "0" },
  "labelMode":  { "@val": "0" },
  "coords":     { "@x": "1.0", "@y": "2.0", "@z": "1.0" },
  "pointSize":  { "@val": "3" },
  "pointStyle": { "@val": "0" }
}
```

#### Numeric Slider Example

```json
{
  "@type": "numeric",
  "@label": "n",
  "show":     { "@object": "true", "@label": "true" },
  "objColor": { "@r": "0", "@g": "0", "@b": "0", "@alpha": "0.0" },
  "value":    { "@val": "3.0" },
  "slider":   {
    "@min": "1", "@max": "10", "@absoluteScreenLocation": "false",
    "@width": "200", "@x": "1.0", "@y": "1.0",
    "@fixed": "false", "@horizontal": "true"
  },
  "animation": { "@step": "1", "@speed": "1", "@type": "1", "@playing": "false" }
}
```

---

### 5.2 `command` — Derived Objects

Used for objects computed by GeoGebra commands (e.g. midpoint, intersection, circle by centre+radius).

**Every command must have `input` and `output`:**

```json
{
  "@name": "<CommandName>",
  "input":  { "@a0": "A", "@a1": "B" },
  "output": { "@a0": "M" }
}
```

- `input` arguments are `@a0`, `@a1`, `@a2`, … in order.
- `output` arguments are `@a0`, `@a1`, … — the labels of the objects the command creates.
- The output object labels must also appear as `element` entries (or `expression` entries) elsewhere in the construction.

#### Common Commands

| `@name` | Inputs | Output | Notes |
|---|---|---|---|
| `"Midpoint"` | two point labels | one point | Midpoint of segment |
| `"Segment"` | two point labels | one segment | |
| `"Line"` | two point labels | one line | Line through two points |
| `"Ray"` | two point labels | one ray | |
| `"Vector"` | two point labels | one vector | |
| `"Circle"` | centre label, radius label/number | one conic | |
| `"CircleSector"` | three point labels | one conic | Centre + two boundary points |
| `"Intersect"` | two object labels | one or more points | Use `@a0`, `@a1` for outputs |
| `"Polygon"` | vertex labels... | polygon + sides | Outputs: polygon, then each segment |
| `"Distance"` | two object labels | one numeric | |
| `"Angle"` | three point labels (or two lines) | one angle | Vertex is middle point |
| `"Area"` | polygon label | one numeric | |
| `"Slope"` | line label | one numeric | |
| `"PerpendicularLine"` | point label, line label | one line | |
| `"PerpendicularBisector"` | two point labels | one line | |
| `"AngleBisector"` | three point labels | one line | |
| `"Reflect"` | object label, mirror label | one object | |
| `"Rotate"` | object label, angle label, centre label | one object | |
| `"Translate"` | object label, vector label | one object | |
| `"Dilate"` | object label, factor label, centre label | one object | |

#### Command Example — Midpoint

```json
{
  "@name": "Midpoint",
  "input":  { "@a0": "A", "@a1": "B" },
  "output": { "@a0": "M" }
}
```

Plus a matching element:
```json
{
  "@type": "point",
  "@label": "M",
  "show":     { "@object": "true", "@label": "true" },
  "objColor": { "@r": "255", "@g": "0", "@b": "0", "@alpha": "0.0" },
  "pointSize": { "@val": "3" }
}
```

#### Polygon Example (outputs polygon + all sides)

```json
{
  "@name": "Polygon",
  "input":  { "@a0": "A", "@a1": "B", "@a2": "C" },
  "output": { "@a0": "poly1", "@a1": "a", "@a2": "b", "@a3": "c" }
}
```

---

### 5.3 `expression`

Used for objects defined by algebraic expressions. Less common but valid:

```json
{
  "@label": "f",
  "@exp":   "x^2 + 1",
  "@type":  "function"
}
```

---

## 6. `objColor` — Colour Reference

```json
"objColor": { "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" }
```

- `@r`, `@g`, `@b`: integers `0`–`255`.
- `@alpha`: float `0.0` (fully opaque line) to `1.0` (fully opaque fill). For filled regions (polygons, circles) use `"0.1"`–`"1.0"`.

---

## 7. Complete Minimal Example

A construction with two free points A, B and their midpoint M:

```json
{
  "geogebra.xml": {
    "geogebra": {
      "@format": "5.0",
      "@version": "5.0.498.0",
      "@xsi:noNamespaceSchemaLocation": "http://www.geogebra.org/ggb.xsd",
      "@xmlns": "",
      "@xmlns:xsi": "http://www.w3.org/2001/XMLSchema-instance",

      "gui": {
        "window": { "@width": "1024", "@height": "768" },
        "settings": { "@ignoreDocument": "false", "@showTitleBar": "true", "@allowStyleBar": "false" },
        "labelingStyle": { "@val": "1" },
        "mouse": { "@reverseWheel": "false" },
        "graphicsSettings": { "@javaLatexFonts": "false" },
        "perspectives": {
          "perspective": {
            "@id": "1",
            "panes":   { "pane": { "@location": "1", "@divider": "0.5", "@orientation": "1" } },
            "views":   { "view": [
              { "@id": "1", "@visible": "true",  "@inframe": "false", "@stylebar": "false", "@location": "1", "@size": "500" },
              { "@id": "2", "@visible": "false", "@inframe": "false", "@stylebar": "false", "@location": "3", "@size": "150" }
            ]},
            "toolbar": { "@show": "true", "@items": "0 39 59 | 1 501 67 , 5 19 , 72 75 76 | 2 15 45 18 65 7 37 | 4 3 8 9 10 , 27 6 , 33 | 17 16 54 11 12 | 22 23 24 , 55 56 57 , 58 , 25 52 49 51 | 14 68 | 30 29 | 53" },
            "show":    { "@axes": "true", "@grid": "false" },
            "input":   { "@show": "true", "@cmd": "false", "@top": "algebra" },
            "dockBar": { "@show": "true", "@east": "true" }
          }
        }
      },

      "euclidianView": {
        "coordSystem": { "@xZero": "215.0", "@yZero": "315.0", "@scale": "50.0", "@xscale": "50.0", "@yscale": "50.0" },
        "evSettings":  { "@axes": "true", "@grid": "false", "@gridIsBold": "false", "@pointCapturing": "3", "@rightAngleStyle": "1" },
        "bgColor":     { "@r": "255", "@g": "255", "@b": "255" },
        "axesColor":   { "@r": "0",   "@g": "0",   "@b": "0"   },
        "gridColor":   { "@r": "192", "@g": "192", "@b": "192" },
        "lineStyle":   { "@axes": "1", "@grid": "10" },
        "axis": [
          { "@id": "0", "@show": "true", "@label": "", "@unitLabel": "", "@tickStyle": "1", "@showNumbers": "true" },
          { "@id": "1", "@show": "true", "@label": "", "@unitLabel": "", "@tickStyle": "1", "@showNumbers": "true" }
        ]
      },

      "kernel": {
        "continuous":  { "@val": "false" },
        "decimals":    { "@val": "4" },
        "angleUnit":   { "@val": "degree" },
        "coordStyle":  { "@val": "0" }
      },

      "construction": {
        "@title": "", "@author": "", "@date": "",
        "element": [
          {
            "@type": "point", "@label": "A",
            "show":      { "@object": "true", "@label": "true" },
            "objColor":  { "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" },
            "coords":    { "@x": "1.0", "@y": "2.0", "@z": "1.0" },
            "pointSize": { "@val": "3" },
            "pointStyle":{ "@val": "0" }
          },
          {
            "@type": "point", "@label": "B",
            "show":      { "@object": "true", "@label": "true" },
            "objColor":  { "@r": "0", "@g": "0", "@b": "255", "@alpha": "0.0" },
            "coords":    { "@x": "4.0", "@y": "1.0", "@z": "1.0" },
            "pointSize": { "@val": "3" },
            "pointStyle":{ "@val": "0" }
          }
        ],
        "command": [
          {
            "@name": "Midpoint",
            "input":  { "@a0": "A", "@a1": "B" },
            "output": { "@a0": "M" }
          }
        ]
      }
    }
  }
}
```

> Note: the output element `M` gets auto-completed by GeoGebra. You may also include it explicitly as an `element` entry with `@type: "point"` and your desired colour/style.

---

## 8. Key Rules Summary

1. **XML attribute values are JSON strings**, `"4"` and `"true"`. Plain `4` and `true` work too.
2. **Attribute keys are prefixed with `@`** — e.g. `"@val"`, `"@label"`, `"@r"`.
3. **Namespace attributes use full key names** — `"@xmlns:xsi"`, `"@xsi:noNamespaceSchemaLocation"`.
4. **Repeated sibling elements become JSON arrays**. For a single one, a plain object is fine.
5. **Every `element` must have `show` and `objColor`** — these are the minimum required visual properties.
6. **Every `command` must have `input` and `output`** — even if empty (`{}`).
7. **Command output labels must match element labels** — GeoGebra links them by name.
8. **`euclidianView` must have both axes** — an array of two objects with `@id: "0"` and `@id: "1"`.
9. **`geogebra.xml` is the only required file** — all others are auto-generated or optional.
10. **Child order does not matter**, the converter writes everything in the order GeoGebra expects.

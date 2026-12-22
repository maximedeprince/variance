# variance-render

Turns graph and layout sheets into pictures. A graph is first rendered to a
backend-independent `DisplayList` (lines, polygons, rectangles, circles, texts, pictures,
each with a tag that tells the user interface what was clicked). The display list is then
painted on screen by the user interface, or encoded in a file, so that what is seen is
exactly what is exported.

## Contents

| Module | Role |
|---|---|
| `graph` | Layout of a graph: margins, scales, axes and their ticks (`graph/axes`), legend (`graph/legend`), annotations placed by the user (`graph/annotations`) |
| `kinds` | The data of each graph type: XY, column, grouped, survival, bubble, parts of a whole, heat map, forest plot, dendrogram; the marks shared by several types (`kinds/marks`) and those that come from analyses (comparison brackets, letters, number at risk) |
| `scale`, `series`, `metrics`, `richtext` | Axis scales and ticks; the summaries plotted (means, errors, quartiles); text measurement with the metrics of the standard fonts; superscripts, subscripts and Greek letters |
| `page`, `notes`, `print`, `picture` | Page layouts; notes sheets; printed tables over several pages; embedded pictures |
| `svg`, `pdf`, `eps`, `emf`, `wmf`, `raster` | The file formats: vector formats written directly, raster formats (PNG, JPEG, TIFF, BMP, PCX) through SVG and `resvg` |
| `fonts` | The DejaVu Sans font embedded in the programs, for the signs that the other fonts lack |

## Design choices

- Rendering is a pure function of the project: the same sheet always gives the same
  display list, and an export is a pure function of the display list. Text is measured with
  fixed metrics (those of the standard PDF fonts), never with the fonts of the system, so a
  graph is laid out the same way on every machine.
- The raster formats draw the text with the fonts of the system, or with a font of the same
  family when it is missing (Liberation Sans for Arial, for example). DejaVu Sans is embedded
  and comes last: a text is always drawn, even on a system without any of these fonts.
- The vector writers share the anchoring of texts (`metrics::baseline_offsets`); each one
  keeps the conventions of its format (Y axis pointing up in PDF and PostScript, logical
  units and object tables in metafiles).
- The painters of the graph types are split by family, and the long ones keep their shared
  state in a struct with one method per kind of mark (for example `Grouped` in
  `kinds/grouped`).

## Tests

```bash
cargo test -p variance-render
```

The tests render graphs of every type and check their geometry and the files written.

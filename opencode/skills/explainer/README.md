# explainer

Renders explanation JSON to one self-contained HTML page, and draws one
diagram or architecture spec as its own interactive page. Agents use it
through the `explainer` skill in `skills/`. The page format lives in `schema/`
and is compiled in: `explainer schema [--example]` prints it, and the tests
render the example.

```sh
explainer page <input.json> --output <page.html> [--overwrite]
explainer diagram <diagram.json> --output <page.html> [--overwrite]
explainer architecture <spec.json> --output <page.html> [--overwrite]
explainer check <page.html>
explainer schema [--example]
```

Exit codes: 0 success; 1 the checker found problems; 2 bad input or a file error.

The blocks come from crates in `crates/`, each with its own binary for the
files that are not pages:

| Crate | Draws | Its binary |
| --- | --- | --- |
| `flow-diagram` | `diagram` blocks: Mermaid flow, sequence and raw diagrams | `flow-diagram mermaid` writes Mermaid source |
| `arch-diagram` | `architecture` blocks: click-through architecture diagrams | `arch-diagram markdown` writes the description |
| `sketch` | `sketch` blocks: drawings of shapes | `sketch svg` writes a standalone SVG |
| `highlight` | Code blocks: offline syntax highlighting | none |
| `markup` | Text checks, inline markup and the input error, for all of them | none |

## Page design

The design lives in `assets/`: `page.html`, `diagram.html` and
`architecture.html` (templates), `style.css`, and `interaction.js` (theme,
width and walkthrough). The interactive diagram script is
`crates/flow-diagram/assets/diagram.js`; the architecture player is
`crates/arch-diagram/assets/architecture.js` and `architecture.css`, which adds
the role colours (`--r-*`) on top of `style.css`. All are compiled into the binary,
so run `just install` after changing them. Templates use `$name` placeholders;
`$$` is a literal dollar sign.

All colors are variables in `:root` (dark) and `:root[data-theme="light"]`
blocks; change them there, not in individual rules. The base palette (page,
text, accent, link, surfaces, buttons) is shared with the pw-report pages and
lives in the `page-theme` crate (`crates/page-theme/assets/theme.css`); the
explainer's own variables are in `style.css`. Sketch paints are the `--sk-*`
variables in the `sketch` crate's `sketch.css`; a page puts them before
`style.css`, so the print rules override its tokens.

The fonts are Latin subsets of Inter (text) and Space Grotesk (headings) in
`crates/page-theme/assets/fonts/`, under the SIL Open Font License (the
`OFL-*.txt` files). The renderer embeds them in each page as base64 `@font-face` rules, so pages need no
network for fonts. Code blocks
are dark in both themes, so the syntax colors (`--t-*`) are defined once in
`:root` and again for print. Layout sizes are the `--page-max`, `--gutter`,
`--layout-gap`, and `--measure` variables. Mermaid needs real colors, so the
diagram palettes are in `diagram.js`; keep them in step with the `--diagram-*`
variables.

The theme, width and contents-panel choices are kept in local storage as
`explainer-theme`, `explainer-width` and `explainer-nav` (`floating` or
`pinned`).

## Testing

Run `cargo nextest run -p explainer -p flow-diagram -p arch-diagram -p sketch -p highlight -p markup` (or `just check`). Also open a
generated page. Check a wide and narrow viewport, both layout and theme
switches, the contents panel (hover, tap, pin, the marked section), diagram pan, zoom, highlighting and editing, keyboard focus,
previous/next buttons, all-steps mode, and print output. Disable JavaScript
once: all explanations, walkthrough steps and diagram sources must remain
readable.

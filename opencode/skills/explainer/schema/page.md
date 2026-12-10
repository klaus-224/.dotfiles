# Page input

Printed by `explainer schema`. `explainer schema --example` prints a
complete example. Render with `explainer page <input.json> --output <page.html>`.

## HTML document input

The file is a JSON object. All content strings are plain text, not Markdown or HTML.
Text is escaped before insertion; prose fields also accept the small inline syntax
described below. Unknown keys are errors so misspelled fields do not silently
disappear. Required fields:

```json
{
  "title": "Use a queue to absorb short bursts",
  "summary": "A queue holds tasks until a worker can process them.",
  "sections": [
    {
      "title": "How it works",
      "blocks": [
        {"type": "p", "text": "The producer adds tasks. The worker takes them when it has capacity."}
      ]
    }
  ]
}
```

The `summary` is the subtitle under the title: at most 2 sentences and 300
characters. Put the detail in the first section.

Optional document fields:

| Field | Value |
| --- | --- |
| `eyebrow` | A short label above the title |
| `lang` | Language tag; defaults to `en` |
| `sources` | List of objects with `label` and absolute HTTP(S) `url` |

The default interface labels are English. For another language, translate the
template and fixed UI strings as well as setting `lang` and translating the content.

Use 1–30 sections and 1–100 blocks per block list. These are guardrails, not targets;
prefer a small document. Each section has `title` and `blocks`. Each block has a
`type` and the fields below. Every block also accepts optional `cite: [1, 2]`, which
links to the corresponding 1-based entries in the document's `sources` list.
Keep citations attached to the block with the supported claim.

| Type | Required fields | Meaning |
| --- | --- | --- |
| `p` | `text` | Paragraph |
| `list` | `items`: list of strings | Unordered list |
| `table` | `caption`, `headers`: strings, `rows`: arrays of strings | Comparison table; each row must match the header count |
| `code` | `text` | Literal code or commands; never executed. Optional `lang`, `file`, `url` (see below) |
| `diagram` | `data`: diagram object (`flow-diagram schema`), `caption` | Interactive Mermaid diagram and text equivalent |
| `architecture` | `data`: architecture spec (`arch-diagram schema`), `caption` | Interactive click-through architecture diagram and text equivalent |
| `details` | `summary`, `blocks` | Native expandable detail; nesting limited to six levels |
| `steps` | `title`, `items`: objects with `title` and `text` | Previous/next walkthrough; all steps remain present without JavaScript. The page numbers the steps, so a step `title` must not start with one (`1. Build`, `Step 2: Ship`) |
| `sketch` | `caption`, `panels` | Drawings made of shapes, shown side by side: for subjects where position and overlap carry the meaning. See below |
| `cards` | `items`: objects with `text`, optional `tag`, `tone`, `title`, `code` | 1–4 cards side by side, such as a before and after comparison |
| `chain` | `items`: objects with `title` and `text` | 2–8 stages read left to right (top to bottom on a phone), such as the hops a request takes |
| `note` | `text` | A quiet aside, such as a limit of the evidence. Never hide a decision in one |

### Inline markup

These fields accept inline markup: the document `summary`, `p.text`, list items,
table cells, step and chain `text`, card `text`, `note.text`, diagram, architecture
and sketch `caption` (block and panel), and details `summary`. Titles,
headings, table captions, and labels stay plain text.

| Write | Result | Use it for |
| --- | --- | --- |
| `` `name` `` | Inline code | File names, commands, identifiers, values |
| `**words**` | Bold | The one or two words the reader must not miss |
| `==words==` | Highlight | A key finding or the decision the reader must make |
| `[label](url)` | Link | Evidence, source code, or another section |
| ``[`file.py:42`](url)`` | Linked inline code | A reference to a specific line of code |
| `\*`, `` \` ``, `\=`, `\[`, `\]`, `\\` | The literal character | Text that would otherwise become markup |

Text inside backticks is never interpreted, so put globs such as `` `src/**/*.ts` ``
in backticks. Markers must touch the words they wrap: `a == b` stays literal.
Link URLs must be complete `http(s)://` URLs, absolute `file:///` paths, or
`#id` links to this page (`#section-2`, `#source-1`). Other schemes are rejected.
Links in a details `summary` are rendered as plain text, because a link inside
the toggle is easy to click by mistake.

Emphasis loses its value when overused. Bold or highlight at most one phrase per
paragraph, and never a whole sentence.

### Sketch blocks

A sketch draws with shapes instead of boxes and arrows. Use it when the
reader must see where things are: a shape crossing a tile, an overlap, a
before and after state. Give each shape a **paint**, never a colour; paints
follow the theme and print in light colours.

```json
{
  "type": "sketch",
  "caption": "Same tile, same parcels. Only the shape each clip reads changes.",
  "legend": [
    {"paint": "frame", "label": "the tile"},
    {"paint": "primary", "label": "the shape"},
    {"paint": "primary", "label": "vertices the clip reads", "mark": "dot"}
  ],
  "defs": {"tile": [{"shape": "rect", "x": 80, "y": 80, "w": 80, "h": 80, "paint": "frame"}]},
  "panels": [
    {
      "tag": "Before", "tone": "bad",
      "alt": "Each parcel is clipped against the whole shape.",
      "view": [340, 320],
      "elements": [
        {"shape": "polygon", "points": [[90, 40], [300, 60], [250, 290]], "paint": "primary"},
        {"shape": "use", "ref": "tile"}
      ],
      "caption": "**Every clip reads every vertex.**"
    }
  ]
}
```

| Field | Value |
| --- | --- |
| `caption` | What the reader should notice across the panels; shown below them |
| `panels` | 1–6 panels, side by side, wrapping on narrow screens |
| `legend` | Optional, up to 10 `{paint, label}` items; `mark: "dot"` shows a dot instead of an area |
| `defs` | Optional named lists of elements, drawn where an element says `{"shape": "use", "ref": "name"}`. A defs entry cannot use another |

Each panel has `alt` (the accessible name: say what the drawing shows),
`view` (`[width, height]` or `[x, y, width, height]` in drawing units),
`elements` (1–500, drawn in order, later on top) and `caption`, plus an
optional `tag` and `tone` (`neutral`, `muted`, `good` or `bad`). Give panels
that the reader compares the same `view`.

| `shape` | Fields |
| --- | --- |
| `rect` | `x`, `y`, `w`, `h`, `paint` |
| `circle` | `x`, `y`, `r`, `paint` |
| `polygon` | `points`: 3–5,000 `[x, y]` pairs, `paint` |
| `line` | `points`: 2–5,000 `[x, y]` pairs, `paint`; an open line, never filled |
| `path` | `d`: SVG path data (commands and numbers only), `paint` |
| `arrow` | `points`: 2–5,000 `[x, y]` pairs, optional `paint` (default `connector`), optional `both: true` for a head at each end. The head sits on the last point |
| `dots` | `points`, optional `r` (default 2), `paint`: one dot per point |
| `text` | `x`, `y`, `text` (at most 200 characters), optional `tone` and `anchor` (`start`, `middle`, `end`) |
| `use` | `ref`: a `defs` name |

Every shape except `text` and `use` accepts `clip`: `[x, y, width, height]`.
Only the part inside that rectangle is drawn, so the same polygon can be drawn
whole and then clipped to show the piece inside a window. Coordinates are
rounded to two decimals.

Labels show at about 12 screen pixels in every panel, whatever its `view`:
the page script sizes them to the panel's width, up to 16.5 drawing units on a
narrow screen. Leave room for that around each label. Without JavaScript,
labels are 11 drawing units high.

| Paint | Looks like | Use it for |
| --- | --- | --- |
| `grid` | Faint lines | Guides such as a map's tile grid |
| `frame` | Dashed outline in the text colour | A boundary or window, such as a tile or viewport |
| `primary` | Accent outline, light fill | The main subject |
| `primary-strong` | Accent outline, strong fill | The part of the subject that matters now |
| `primary-faint` | Faint dashed accent outline | The subject's ignored or former extent |
| `primary-hatch` | Accent hatching | An area such as an excluded region |
| `secondary` | Orange outline and fill | Other items, such as features or records |
| `secondary-ghost` | Orange dashed outline | An item's removed or ignored part |
| `tertiary` | Purple outline and fill | A third group, such as the server side |
| `tertiary-ghost` | Purple dashed outline | A zone or boundary for that group |
| `route` | Thick blue line, never filled | A line on a map, a path or a wire |
| `connector` | Thin muted line, never filled | An arrow between parts; the default for `arrow` |
| `highlight` | Thick outline in the strongest text colour | The one item to look at |
| `good` | Green outline and fill | A correct or kept result |
| `bad` | Red hatching | A wrong result |

Colour never carries meaning alone: label wrong or kept parts with `text`, and
name each paint in the legend. Compute coordinates with a script when a shape
has many points; do not type them by hand.

### Code blocks

A `code` block accepts three optional fields:

| Field | Value |
| --- | --- |
| `lang` | Language for syntax highlighting. Omit it, or use `text`, for no colours |
| `file` | Label in the block header, usually a path such as `src/page.rs:42-60` |
| `url` | Link for the `file` label: `http(s)://`, `file:///`, or `#id`. Requires `file` |

```json
{
  "type": "code",
  "lang": "python",
  "file": "src/page.rs:42",
  "url": "https://github.com/owner/repo/blob/<commit>/src/page.rs#L42",
  "text": "def render(data):\n    return page"
}
```

Supported `lang` values: `python` (`py`), `javascript` (`js`, `jsx`, `mjs`, `cjs`),
`typescript` (`ts`, `tsx`), `go`, `rust` (`rs`), `json` (`jsonc`), `shell` (`sh`,
`bash`, `zsh`, `console`), `nix`, `lua`, `yaml` (`yml`), `toml`, `sql`, `css`,
`html` (`xml`, `svg`), and `diff` (`patch`). An unknown name is an error.

The highlighter is a small offline tokenizer, not a parser. It colours comments,
strings, keywords, literals, numbers, function names, keys, shell variables and
flags, and diff lines. Unusual syntax may be coloured imperfectly, but the text is
always preserved exactly. Prefer a commit permalink over a branch link so the
line numbers stay correct.

### Architecture blocks

An `architecture` block's `data` is the spec that `explainer architecture`
and `arch-diagram` take, without `title`, `summary` and `lang`: those are page fields, and the
block rejects them. The section heading and the block's `caption` introduce the
diagram, so the block shows no title, subtitle or header of its own. Its
"Diagram explanation" starts at `h3`.

Never put a rendered architecture page inside an explainer page (an `iframe`,
or pasted HTML): it brings its own header, title, subtitle and switches. Use
the block. A page may hold several, also inside `details`, and each keeps its own
flow, mode, zoom and layout. The player and its styles are embedded only when
the page has one; it needs no network.

Keep key findings outside `details`. Each diagram's text equivalent includes its
description and generated relationships. Walkthrough controls use native buttons
and announce the current step. Print styles show all steps, and the print handler
opens disclosures temporarily. Browser print behavior can vary, so inspect the
result if PDF or print is a deliverable.

## The page

Pages open in the dark theme and the narrow layout, in one column: headings in
Space Grotesk, text in Inter, both embedded. Two header switches change them:
`Light theme`, and `Wide layout`, which removes the page width cap and allows
longer lines of prose.

The section list is a `Contents` tab that floats at the page edge. Hovering or
focusing it opens the list; on a touch screen a tap opens it. On screens at
least 1320 px wide, `Pin` keeps the list open beside the page. The list marks
the section being read. All three choices are kept in the browser's local
storage. Without JavaScript the switches and `Pin` are hidden, and hover and
focus still open the list. Print hides the list and always uses light colors
and the full page width.

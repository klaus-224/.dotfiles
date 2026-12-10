---
name: explainer
description: Use when a substantial explanation, multi-part plan, or decision with tradeoffs should be one self-contained HTML page, or when order, branching, dependencies, an exchange between parts, or a system's structure would be clearer as a diagram. Makes HTML explanation pages, Mermaid diagrams for a chat reply, PR, issue or doc, and interactive click-through architecture diagrams with step-by-step flows and modes such as dev and prod.
allowed-tools: Bash(explainer *), Bash(~/.local/bin/explainer *), Bash(flow-diagram *), Bash(~/.local/bin/flow-diagram *), Bash(arch-diagram *), Bash(~/.local/bin/arch-diagram *), Bash(sketch *), Bash(~/.local/bin/sketch *)
---

# explainer

`explainer` renders JSON to self-contained HTML pages and interactive diagram
pages. Three more binaries own the block formats and the files that are not
pages: `flow-diagram` (Mermaid source), `arch-diagram` (an architecture
description in Markdown) and `sketch` (a standalone SVG). Each binary owns its
input format: read it with its `schema` command before you write JSON. Do not
guess fields; unknown fields are errors.

## Quick start

```sh
out=~/Documents/documentation/<task-slug>
mkdir -p "$out"
explainer schema                      # the page format
explainer schema --example            # a complete example
# write "$out/page.json"
explainer page "$out/page.json" --output "$out/page.html"
explainer check "$out/page.html"
open "$out/page.html"
```

## Commands

### Input formats

```sh
explainer schema                      # explanation page JSON
flow-diagram schema                   # one flow, sequence or raw Mermaid diagram
arch-diagram schema                   # architecture spec: nodes, flows, modes
sketch schema                         # a sketch: panels of shapes
flow-diagram schema --example         # a complete example; each binary has one
```

### Pages

```sh
explainer page in.json --output page.html
# an intended revision of an earlier render
explainer page in.json --output page.html --overwrite
```

### Diagrams

```sh
# Mermaid source, for a PR, issue or doc that renders Mermaid
flow-diagram mermaid d.json --output d.mmd
# one interactive diagram on its own page
explainer diagram d.json --output d.html
# click-through architecture page, and its Markdown description
explainer architecture spec.json --output arch.html
arch-diagram markdown spec.json --output arch.md
```

### Sketch as an image

```sh
sketch schema                         # a page's sketch block, on its own
# one standalone SVG, for a PR, issue or doc that shows images
sketch svg sketch.json --output sketch.svg [--theme light|dark]
```

### Check

```sh
explainer check page.html             # 0 pass, 1 findings, 2 cannot read
```

Every render, by any of the four binaries, prints the absolute output path and exits 0. Bad input or a file
error exits 2, with a message that names the field, such as
`flows[deploy].steps[3].to: unknown node "dbb"`. A render refuses to replace an
existing file without `--overwrite`, and a failed render never touches an
earlier output.

## Where the output goes

| Destination | Do this |
| --- | --- |
| A substantial explanation | `explainer page`; put diagrams in its `diagram`, `architecture` and `sketch` blocks |
| A PR, issue, or doc that renders Mermaid | `flow-diagram mermaid … --output x.mmd`, then paste it in a ```` ```mermaid ```` block |
| A diagram on its own | `explainer diagram … --output x.html` |
| A picture of a before and after state, or a folder tree, in a PR | `sketch svg sketch.json --output x.svg`; drag the file into the PR |
| How a request or data moves through a system | `explainer architecture … --output x.html` and `arch-diagram markdown … --output x.md` |
| A short chat reply | A ```` ```mermaid ```` block, if the client renders it; otherwise a short list |

Inside a page, use the block. Never embed a rendered page in another page.

## Files

Write inputs and outputs to `~/Documents/documentation/<task-slug>/`, never into a
repository or this skill's folder, and do not commit them. Ask before adding a
diagram file to a repository. To revise, edit the JSON and render again; never
edit generated HTML.

## Judgment

- Write the prose by your writing rules.
- Interactions must answer a real question: reveal a step, compare
  alternatives, or expose supporting detail. The essential explanation must stay
  readable without JavaScript and when printed.
- Prefer `flow` and `sequence` diagrams over raw `mermaid`: the tool generates
  safe Mermaid and a text list of every relationship. A raw diagram's only text
  equivalent is its `description`, so make that complete.
- Pick the picture by what the reader must see. Order, branching or an
  exchange: a `diagram`. A system's parts and paths: an `architecture`.
  Position, overlap or a before and after state: a `sketch`. A few stages in a
  line: a `chain`.
- In a sketch, draw the real mechanism at a readable scale, not a decoration.
  Panels the reader compares share one `view` and differ only in what changed.
  Tag them (`Before` and `After`, `Wrong` and `Right`), name every paint in the
  legend, and label wrong or kept parts with text, not colour alone. Compute
  many-point shapes with a script; never invent numbers in a drawing.
- Use `cards` for a short side-by-side comparison, and `note` for a limit of
  the evidence. Keep a decision the reader must make in the main text.

## Before you reply

- `explainer check` does not run JavaScript, so it cannot tell whether Mermaid
  draws. Open HTML output in a browser if one is available and look at it.
- Say which checks you actually performed.
- Give the main answer in chat with the actual path to the file. Do not paste
  the HTML. Do not claim a page was opened or published unless it was.

## Task guides

- `references/architecture-from-code.md`: build an architecture diagram from a codebase.
- `references/diagram-in-a-pr.md`: put a diagram in a PR, issue, or doc.
- `references/revise-a-page.md`: change a page, and check it in a browser.

If a binary is not found, run it from `~/.local/bin/`. If that is missing,
tell the user to run `just install` in the work-tools repo. Without shell
access, write a standalone HTML page by hand; without file access, explain in
chat and say why.

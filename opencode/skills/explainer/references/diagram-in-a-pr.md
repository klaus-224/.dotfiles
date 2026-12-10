# Put a diagram in a PR, issue, or doc

GitHub, GitLab and most doc tools render Mermaid in a fenced block.

```sh
out=~/Documents/documentation/<task-slug>
flow-diagram schema              # read the format
# write "$out/diagram.json": a flow or sequence diagram
flow-diagram mermaid "$out/diagram.json" --output "$out/diagram.mmd"
explainer diagram "$out/diagram.json" --output "$out/diagram.html"
open "$out/diagram.html"              # confirm it draws
```

Paste the `.mmd` source in a ```` ```mermaid ```` block. The checker cannot run
Mermaid, so look at the HTML once before you paste.

For an architecture diagram, render its `.md` with
`arch-diagram markdown spec.json --output arch.md` and paste or attach that:
it describes every component and flow in text.

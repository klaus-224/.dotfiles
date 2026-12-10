# Change a page and check it

Edit the JSON and render again with `--overwrite`. Never edit the generated
HTML: the next render replaces it.

```sh
out=~/Documents/documentation/<task-slug>
explainer page "$out/page.json" --output "$out/page.html" --overwrite
explainer check "$out/page.html"
open "$out/page.html"
```

In the browser, check a wide and a narrow viewport, the `Light theme` and
`Wide layout` switches, the `Contents` panel (hover, tap and `Pin`), sketches
in both themes, diagram pan, zoom, highlighting and editing, keyboard
focus, previous/next buttons, all-steps mode, and print output. Fix clipping and
overlaps in the JSON. The static checker is not a browser or an accessibility
audit.

For a custom chart or simulation the format cannot express, start from the
generated HTML or write standalone HTML. Keep CSS and scripts embedded (Mermaid
excepted), label assumptions, keep keyboard and no-JavaScript access, and run
`explainer check` on the result. The JSON fields never accept raw HTML, CSS or
JavaScript.

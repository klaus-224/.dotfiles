# Build an architecture diagram from code

1. Read what the user gave you first: code, README, API spec. List the
   components, the operations that become flows, and the calls inside each.
   Do not invent services, calls, ports or numbers; ask for the real code path
   when unsure.
2. Read the format and an example:

   ```sh
   arch-diagram schema
   arch-diagram schema --example
   ```

3. Plan the grid so wires do not cross, then write the spec to
   `~/Documents/documentation/<task-slug>/architecture.json`.
4. Render both files and check the page:

   ```sh
   out=~/Documents/documentation/<task-slug>
   explainer architecture "$out/architecture.json" --output "$out/architecture.html"
   arch-diagram markdown "$out/architecture.json" --output "$out/architecture.md"
   explainer check "$out/architecture.html"
   open "$out/architecture.html"
   ```

5. Step through every flow in every mode. Fix crossing wires by moving nodes.
6. Give the user both paths and say what you checked.

Inside an explainer page, put the spec in an `architecture` block instead,
without `title`, `summary` and `lang`. Still render the `.md` when the reader
also needs it in a PR or doc.

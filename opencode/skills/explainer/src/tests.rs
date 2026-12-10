//! Tests over whole documents, ported from the Python tool's suite.

use serde_json::{Value, json};

use crate::{check, render_document};

const EXAMPLE: &str = include_str!("../schema/examples/page.json");

fn example() -> Value {
    serde_json::from_str(EXAMPLE).unwrap()
}

fn render(document: &Value) -> crate::Result<String> {
    render_document(&document.to_string())
}

fn error(document: &Value) -> String {
    render(document).unwrap_err().to_string()
}

fn first_blocks(document: &mut Value) -> &mut Value {
    &mut document["sections"][0]["blocks"]
}

fn paragraph(value: &str) -> String {
    let mut document = example();
    document["sections"] = json!([document["sections"][0].clone()]);
    *first_blocks(&mut document) = json!([{"type": "p", "text": value}]);
    render(&document).unwrap()
}

#[test]
fn complete_example_has_valid_references() {
    let html = render(&example()).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());
    assert!(html.contains("data-diagram"));
    assert!(html.contains("const explainerPristine"));
}

#[test]
fn plain_text_cannot_inject_markup() {
    let mut document = example();
    document["title"] = json!(r#"</title><script>alert("title")</script>"#);
    document["summary"] = json!("<img src=x onerror=alert(1)>");
    first_blocks(&mut document)[0]["text"] = json!(r#"</p><script>alert("body")</script>"#);
    let html = render(&document).unwrap();
    assert!(!html.contains("<script>alert"));
    assert!(!html.contains("<img src=x"));
    assert!(html.contains("&lt;img"));
    assert_eq!(check(&html), Vec::<String>::new());
}

#[test]
fn executable_source_url_rejected() {
    let mut document = example();
    document["sources"][0]["url"] = json!("javascript:alert(1)");
    assert!(error(&document).contains("source URL"));
}

#[test]
fn unknown_field_rejected() {
    let mut document = example();
    document["sectons"] = json!([]);
    assert!(error(&document).contains("unknown field `sectons`"));
    let mut document = example();
    first_blocks(&mut document)[0]["txt"] = json!("x");
    assert!(error(&document).contains("unknown field `txt`"));
}

#[test]
fn source_index_must_exist() {
    let mut document = example();
    first_blocks(&mut document)[0]["cite"] = json!([3]);
    assert!(error(&document).contains("cite"));
}

#[test]
fn table_row_count_must_match() {
    let mut document = example();
    *first_blocks(&mut document) = json!([{"type": "table", "caption": "Test", "headers": ["A", "B"], "rows": [["Only one"]]}]);
    assert!(error(&document).contains("table row"));
}

#[test]
fn repeated_diagrams_have_unique_ids() {
    let mut document = example();
    let block = first_blocks(&mut document)[1].clone();
    first_blocks(&mut document)
        .as_array_mut()
        .unwrap()
        .push(block);
    assert_eq!(check(&render(&document).unwrap()), Vec::<String>::new());
}

#[test]
fn walkthrough_content_exists_without_javascript() {
    let html = render(&example()).unwrap();
    for phrase in ["State the answer", "Show the mechanism", "Name the limit"] {
        assert!(html.contains(&format!("<h4>{phrase}</h4>")), "{phrase}");
    }
    assert!(!html.contains("<li hidden"));
}

#[test]
fn diagram_source_and_text_equivalent_exist_without_javascript() {
    let html = render(&example()).unwrap();
    assert!(html.contains("<code>flowchart TD\n"));
    assert!(html.contains("<summary>Diagram explanation</summary>"));
    assert!(html.contains(
        "<li>What does the user need to understand? → A clear, short answer: A simple fact</li>"
    ));
    assert!(html.contains(r#"<div class="diagram-stage" tabindex="0""#));
    assert!(html.contains("hidden><div class=\"diagram-canvas\"></div>"));
}

#[test]
fn diagram_labels_are_escaped() {
    let mut document = example();
    first_blocks(&mut document)[1]["data"]["nodes"][0]["label"] = json!(r#"<script>& "test""#);
    let html = render(&document).unwrap();
    assert!(!html.contains("<script>&"));
    assert!(html.contains("#lt;script#gt;#amp; #quot;test#quot;"));
}

#[test]
fn raw_mermaid_diagram_renders() {
    let mut document = example();
    *first_blocks(&mut document) = json!([{
        "type": "diagram", "caption": "States",
        "data": {"type": "mermaid", "title": "Job states", "description": "A job is queued, then runs.",
                 "source": "stateDiagram-v2\n    [*] --> Queued\n    Queued --> Running\n"}
    }]);
    let html = render(&document).unwrap();
    assert!(html.contains(
        "<code>stateDiagram-v2\n    [*] --&gt; Queued\n    Queued --&gt; Running</code>"
    ));
    assert_eq!(check(&html), Vec::<String>::new());
}

#[test]
fn diagram_type_and_fields_checked() {
    let mut document = example();
    first_blocks(&mut document)[1]["data"]["type"] = json!("pie");
    assert!(error(&document).contains("unknown variant `pie`"));
    let mut document = example();
    first_blocks(&mut document)[1]["data"]["edges"][0]["to"] = json!("missing");
    assert!(error(&document).contains("unknown node"));
}

#[test]
fn checker_finds_broken_anchor() {
    let html = render(&example())
        .unwrap()
        .replace(r##"href="#section-1""##, r##"href="#missing""##);
    assert!(check(&html).contains(&"Unresolved reference: missing".to_owned()));
}

#[test]
fn checker_needs_document_title() {
    let html = render(&example()).unwrap();
    let start = html.find("<title>").unwrap();
    let end = html.find("</title>").unwrap() + "</title>".len();
    let html = format!("{}{}", html.get(..start).unwrap(), html.get(end..).unwrap());
    assert!(check(&html).contains(&"Missing title text".to_owned()));
}

#[test]
fn checker_finds_external_asset() {
    let html = render(&example()).unwrap().replacen(
        "</head>",
        r#"<script src="https://example.com/a.js"></script></head>"#,
        1,
    );
    assert!(check(&html).contains(&"script depends on a separate resource".to_owned()));
}

#[test]
fn inline_markup_renders_and_escapes_content() {
    let html = paragraph(
        "Use `a<b>` with **care <i>** and ==this== [docs](https://example.com/?a=1&b=2).",
    );
    assert!(html.contains(r#"<code class="inline">a&lt;b&gt;</code>"#));
    assert!(html.contains("<strong>care &lt;i&gt;</strong>"));
    assert!(html.contains("<mark>this</mark>"));
    assert!(html.contains(r#"<a href="https://example.com/?a=1&amp;b=2">docs</a>"#));
    assert_eq!(check(&html), Vec::<String>::new());
}

#[test]
fn inline_link_can_wrap_code_and_target_a_section() {
    let html = paragraph("See [`render.rs:42`](file:///tmp/render.rs) and [above](#section-1).");
    assert!(html.contains(
        r#"<a href="file:///tmp/render.rs"><code class="inline">render.rs:42</code></a>"#
    ));
    assert!(html.contains(r##"<a href="#section-1">above</a>"##));
}

#[test]
fn unsafe_inline_link_rejected() {
    for url in [
        "javascript:alert",
        "data:text/html,x",
        "file:relative",
        "//example.com",
    ] {
        let mut document = example();
        *first_blocks(&mut document) = json!([{"type": "p", "text": format!("[x]({url})")}]);
        assert!(error(&document).contains("link"), "{url}");
    }
}

#[test]
fn inline_markers_stay_literal_when_escaped_or_in_code() {
    let html = paragraph(r"Glob src/**/*.ts, `a **b**`, \*\*not bold\*\*, and a == b == c.");
    assert!(html.contains("src/**/*.ts"));
    assert!(html.contains(r#"<code class="inline">a **b**</code>"#));
    assert!(html.contains("**not bold**"));
    assert!(html.contains("a == b == c"));
    assert!(!html.contains("<strong>"));
    assert!(!html.contains("<mark>"));
}

#[test]
fn code_span_inside_emphasis_is_kept_whole() {
    let html = paragraph("**run `a**b` first**");
    assert!(html.contains(r#"<strong>run <code class="inline">a**b</code> first</strong>"#));
}

#[test]
fn disclosure_summary_drops_links() {
    let mut document = example();
    *first_blocks(&mut document) = json!([{"type": "details", "summary": "See [docs](https://example.com)",
                                           "blocks": [{"type": "p", "text": "x"}]}]);
    assert!(
        render(&document)
            .unwrap()
            .contains("<summary>See docs</summary>")
    );
}

#[test]
fn code_block_highlights_and_links_source() {
    let mut document = example();
    *first_blocks(&mut document) = json!([{
        "type": "code", "lang": "py", "file": "app.py:3", "url": "https://example.com/app.py#L3",
        "text": "def run(x):\n    return \"<ok>\"  # done"
    }]);
    let html = render(&document).unwrap();
    assert!(html.contains(r#"<a href="https://example.com/app.py#L3"><code>app.py:3</code></a>"#));
    assert!(html.contains(r#"<span class="code-lang">Python</span>"#));
    assert!(html.contains(r#"<span class="t-kw">def</span> <span class="t-fn">run</span>"#));
    assert!(html.contains(r#"<span class="t-str">&quot;&lt;ok&gt;&quot;</span>"#));
    assert!(html.contains(r#"<span class="t-com"># done</span>"#));
    assert_eq!(check(&html), Vec::<String>::new());
}

#[test]
fn short_inline_code_in_table_cells_stays_on_one_line() {
    let long_path = "apps/playwright-tests/data/.auth/manual-qc/sessions/x.path";
    let mut document = example();
    *first_blocks(&mut document) = json!([
        {"type": "table", "caption": "Scripts", "headers": ["Script"],
         "rows": [["`citation-pages.sh` and [`share-link.sh`](https://example.com/s)"], [format!("`{long_path}`")]]},
        {"type": "p", "text": "`citation-pages.sh`"}
    ]);
    let html = render(&document).unwrap();
    assert!(html.contains(r#"<td><code class="inline nobr">citation-pages.sh</code>"#));
    assert!(html.contains(
        r#"<a href="https://example.com/s"><code class="inline nobr">share-link.sh</code></a>"#
    ));
    assert!(html.contains(&format!(r#"<code class="inline">{long_path}</code>"#)));
    assert!(html.contains(r#"<p><code class="inline">citation-pages.sh</code></p>"#));
}

#[test]
fn code_block_field_errors() {
    for (extra, message) in [
        (json!({"lang": "klingon"}), "unknown language"),
        (json!({"url": "https://example.com"}), "also give file"),
        (json!({"file": "a.py", "url": "javascript:x"}), "code.url"),
    ] {
        let mut block = json!({"type": "code", "text": "x"});
        block
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let mut document = example();
        *first_blocks(&mut document) = json!([block]);
        assert!(error(&document).contains(message), "{message}");
    }
}

#[test]
fn plain_code_block_is_unchanged() {
    let mut document = example();
    *first_blocks(&mut document) = json!([{"type": "code", "text": "a < b"}]);
    assert!(
        render(&document)
            .unwrap()
            .contains(r#"<pre tabindex="0" aria-label="Code example"><code>a &lt; b</code></pre>"#)
    );
}

#[test]
fn width_toggle_is_present_and_progressive() {
    let html = render(&example()).unwrap();
    assert!(html.contains(r#"data-width="narrow""#));
    assert!(html.contains(r#"data-width-toggle aria-pressed="false" hidden"#));
}

#[test]
fn diagram_page_passes_checks() {
    let json = flow_diagram::schema(true);
    let html = crate::render_diagram_page(json).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());
    assert!(
        flow_diagram::source(json)
            .unwrap()
            .starts_with("flowchart TD\n")
    );
}

#[test]
fn checker_allows_only_the_pinned_mermaid_script() {
    let html = render(&example()).unwrap();
    assert!(html.contains("cdn.jsdelivr.net/npm/mermaid@"));
    assert_eq!(check(&html), Vec::<String>::new());
    let tampered = html.replacen(r#" integrity=""#, r#" data-x=""#, 1);
    assert!(check(&tampered).contains(&"script depends on a separate resource".to_owned()));
}

#[test]
fn architecture_page_passes_checks_and_needs_no_network() {
    let json = arch_diagram::schema(true);
    let html = crate::render_architecture_page(json).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());
    assert!(!html.contains("cdn.jsdelivr.net"));
    assert!(html.contains(r#"<script type="application/json" id="arch-data" data-arch-data>"#));
    assert!(html.contains(
        "<h2 class=\"arch-words-title\" id=\"arch-words-title\">Diagram explanation</h2>"
    ));
    assert!(html.contains("<title>Deploy pipeline</title>"));
    assert!(!html.contains("$title") && !html.contains("$content"));
}

#[test]
fn architecture_page_rejects_bad_spec() {
    let error = crate::render_architecture_page(r#"{"title":"T"}"#)
        .unwrap_err()
        .to_string();
    assert!(error.contains("missing field"), "{error}");
}

const ARCHITECTURE: &str = arch_diagram::schema(true);

/// The architecture example as a block: without the page-only fields.
fn architecture_block(caption: &str) -> Value {
    let mut data: Value = serde_json::from_str(ARCHITECTURE).unwrap();
    for field in ["title", "summary", "lang"] {
        data.as_object_mut().unwrap().remove(field);
    }
    json!({"type": "architecture", "caption": caption, "data": data})
}

/// Every `id="…"` value in the page, in order.
fn ids(html: &str) -> Vec<&str> {
    html.split(" id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn architecture_blocks_embed_with_unique_ids() {
    let mut document = example();
    let blocks = first_blocks(&mut document).as_array_mut().unwrap();
    blocks.push(architecture_block("The deploy pipeline, **step by step**."));
    blocks.push(json!({
        "type": "details",
        "summary": "Again, inside a disclosure",
        "blocks": [architecture_block("The same pipeline.")],
    }));
    let html = render(&document).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());

    let all = ids(&html);
    let mut unique = all.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(all.len(), unique.len(), "duplicate IDs: {all:?}");

    assert_eq!(html.matches("data-arch-figure>").count(), 2);
    assert_eq!(html.matches("data-arch-data>").count(), 2);
    assert!(!html.contains(r#"id="arch-data""#));
    assert!(
        html.contains(
            "<figcaption>The deploy pipeline, <strong>step by step</strong>.</figcaption>"
        )
    );
    // Sections are h2, so each diagram's explanation starts at h3.
    assert_eq!(html.matches(r#"<h3 class="arch-words-title""#).count(), 2);
    assert!(!html.contains(r#"<h2 class="arch-words-title""#));
    // The player and its styles are embedded once, with Mermaid still loaded.
    assert_eq!(html.matches("function mount(figure)").count(), 1);
    assert_eq!(html.matches("--r-user:").count(), 2, "dark and light");
    assert!(html.contains("cdn.jsdelivr.net/npm/mermaid@"));
    // No page header of its own: no title, summary or theme switches.
    let title = serde_json::from_str::<Value>(ARCHITECTURE).unwrap()["title"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(!html.contains(&title), "the spec title is not shown");
    assert_eq!(
        html.matches("data-theme-toggle").count(),
        2,
        "page header only"
    );
}

#[test]
fn architecture_block_rejects_page_only_fields() {
    for (field, value) in [
        ("title", json!("Deploy pipeline")),
        ("summary", json!("How code ships.")),
        ("lang", json!("en")),
    ] {
        let mut document = example();
        let mut block = architecture_block("Caption");
        block["data"][field] = value;
        first_blocks(&mut document)
            .as_array_mut()
            .unwrap()
            .push(block);
        let message = error(&document);
        assert!(
            message.contains("not allowed in an architecture block"),
            "{message}"
        );
    }
}

#[test]
fn summary_is_at_most_two_sentences() {
    let mut document = example();
    document["summary"] = json!("One. Two. Three.");
    assert!(error(&document).contains("summary: at most 2 sentences"));
    document["summary"] = json!("One sentence. And a second one.");
    render(&document).unwrap();
}

#[test]
fn architecture_page_needs_title_and_summary() {
    let mut spec: Value = serde_json::from_str(ARCHITECTURE).unwrap();
    spec.as_object_mut().unwrap().remove("summary");
    let message = crate::render_architecture_page(&spec.to_string())
        .unwrap_err()
        .to_string();
    assert!(message.contains("summary: required"), "{message}");
}

#[test]
fn pages_without_architecture_skip_its_player() {
    let html = render(&example()).unwrap();
    assert!(!html.contains("function mount(figure)"));
    assert!(!html.contains("--r-user:"));
}

#[test]
fn architecture_block_checks_its_spec() {
    let mut document = example();
    let mut block = architecture_block("Caption");
    block["data"]["colour"] = json!("red");
    first_blocks(&mut document)
        .as_array_mut()
        .unwrap()
        .push(block);
    assert!(error(&document).contains("unknown field `colour`"));

    let mut document = example();
    let mut block = architecture_block("Caption");
    block["data"]["flows"][0]["steps"][0]["from"] = json!("nowhere");
    first_blocks(&mut document)
        .as_array_mut()
        .unwrap()
        .push(block);
    let message = error(&document);
    assert!(message.contains("unknown node"), "{message}");
}

#[test]
fn step_titles_must_not_number_themselves() {
    let walkthrough = |title: &str| {
        let mut document = example();
        *first_blocks(&mut document) = json!([{"type": "steps", "title": "Walkthrough",
            "items": [{"title": title, "text": "Do it."}]}]);
        render(&document)
    };
    for title in [
        "1. Marker check",
        "2) Build",
        "3: Ship",
        "4 - Deploy",
        "5 — Verify",
        "Step 6",
        "step 7: Done",
        "  8. Indented",
    ] {
        let message = walkthrough(title).unwrap_err().to_string();
        assert!(
            message.contains("step.title: starts with a step number"),
            "{title}: {message}"
        );
    }
    for title in [
        "2FA setup",
        "3 retries, then fail",
        "1.5 GB upload",
        "Steps to follow",
        "Marker check",
    ] {
        walkthrough(title).unwrap_or_else(|e| panic!("{title}: {e}"));
    }

    let mut document = example();
    let mut block = architecture_block("Caption");
    block["data"]["flows"][0]["steps"][0]["title"] = json!("1. Push");
    first_blocks(&mut document)
        .as_array_mut()
        .unwrap()
        .push(block);
    let message = error(&document);
    assert!(
        message.contains(".title: starts with a step number"),
        "{message}"
    );
}

fn sketch_block() -> Value {
    json!({
        "type": "sketch",
        "caption": "The **tile** cuts the shape.",
        "legend": [
            {"paint": "frame", "label": "tile"},
            {"paint": "primary", "label": "vertex", "mark": "dot"}
        ],
        "defs": {"grid": [{"shape": "line", "points": [[0, 0], [0, 100]], "paint": "grid"}]},
        "panels": [
            {
                "tag": "Before", "tone": "bad",
                "alt": "The whole shape <b>",
                "view": [100, 100],
                "elements": [
                    {"shape": "use", "ref": "grid"},
                    {"shape": "polygon", "points": [[10, 10], [90, 10], [50, 90]], "paint": "primary", "clip": [0, 0, 50, 50]},
                    {"shape": "dots", "points": [[10, 10], [90, 10]], "paint": "primary"},
                    {"shape": "rect", "x": 60, "y": 60, "w": 20, "h": 20, "paint": "bad", "clip": [0, 0, 50, 50]},
                    {"shape": "path", "d": "M0,0 L10,10 Z", "paint": "frame"},
                    {"shape": "text", "x": 5, "y": 95, "text": "<tile>", "tone": "muted"}
                ],
                "caption": "Uses `ST_Intersection`."
            },
            {
                "tag": "After", "tone": "good",
                "alt": "Only the piece",
                "view": [0, 0, 100, 100],
                "elements": [{"shape": "circle", "x": 50, "y": 50, "r": 5, "paint": "primary-strong"}],
                "caption": "Smaller."
            }
        ]
    })
}

/// The example's first section, which has no sketch, plus `block`.
fn with_block(block: Value) -> Value {
    let mut document = example();
    document["sections"] = json!([document["sections"][0].clone()]);
    first_blocks(&mut document)
        .as_array_mut()
        .unwrap()
        .push(block);
    document
}

#[test]
fn sketch_renders_accessible_themed_panels() {
    let html = render(&with_block(sketch_block())).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());
    assert!(html.contains(r#"<span class="tag tag-bad">Before</span>"#));
    assert!(html.contains("The whole shape &lt;b&gt;</title>"));
    assert!(html.contains("&lt;tile&gt;</text>"));
    assert!(html.contains("<code class=\"inline\">ST_Intersection</code>"));
    // One clip rectangle shared by both clipped shapes, with a panel-scoped ID.
    assert_eq!(html.matches("<clipPath id=").count(), 1);
    assert_eq!(html.matches(r#"clip-path="url(#block-"#).count(), 2);
    // Hatched paints fill with the panel's own pattern.
    assert!(html.contains(r#"class="sk-bad" fill="url(#block-"#));
    // The defs entry is drawn in place.
    assert!(html.contains(r#"class="sk-grid sk-open""#));
    assert!(html.contains("sk-swatch-dot sk-sw-primary"));
}

#[test]
fn sketch_rejects_bad_input() {
    let cases = [
        (
            "/panels/0/elements/4/d",
            json!("M0,0 L10,10 Z\" onload=\"x"),
            "path data",
        ),
        (
            "/panels/0/elements/0/ref",
            json!("nope"),
            "unknown defs entry",
        ),
        (
            "/panels/0/view",
            json!([1, 2, 3]),
            "expected [width, height]",
        ),
        ("/panels/0/elements/3/w", json!(-5), "positive number"),
        ("/panels/0/elements/3/x", json!(1e9), "expected a number"),
        (
            "/panels/0/elements/1/paint",
            json!("red"),
            "unknown variant",
        ),
        (
            "/panels/0/elements/1/points",
            json!([[0, 0], [1, 1]]),
            "expected 3",
        ),
    ];
    for (pointer, value, expected) in cases {
        let mut block = sketch_block();
        *block.pointer_mut(pointer).unwrap() = value;
        let message = error(&with_block(block));
        assert!(message.contains(expected), "{pointer}: {message}");
    }
    let mut block = sketch_block();
    block["defs"]["grid"] = json!([{"shape": "use", "ref": "grid"}]);
    assert!(error(&with_block(block)).contains("cannot use another defs entry"));
}

#[test]
fn cards_chain_and_note_render() {
    let mut document = example();
    let blocks = first_blocks(&mut document).as_array_mut().unwrap();
    blocks.push(json!({"type": "cards", "items": [
        {"tag": "Before", "tone": "bad", "code": "a × b <c>", "text": "Slow."},
        {"tag": "After", "tone": "good", "title": "Fast", "text": "Uses `x`."}
    ]}));
    blocks.push(json!({"type": "chain", "items": [
        {"title": "Build", "text": "Writes SQL."},
        {"title": "Run", "text": "Runs it."}
    ]}));
    blocks.push(json!({"type": "note", "text": "No after-measurement."}));
    let html = render(&document).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());
    assert!(html.contains(r#"<p class="card-code"><code>a × b &lt;c&gt;</code></p>"#));
    assert!(html.contains("<h3>Fast</h3>"));
    assert!(html.contains(r#"<ol class="chain"><li><b>Build</b>Writes SQL.</li>"#));
    assert!(html.contains(r#"<p class="note">No after-measurement.</p>"#));

    let mut short = example();
    first_blocks(&mut short)
        .as_array_mut()
        .unwrap()
        .push(json!({"type": "chain", "items": [{"title": "Only", "text": "One."}]}));
    assert!(error(&short).contains("chain.items: expected 2"));
}

#[test]
fn contents_panel_floats_and_pins_progressively() {
    let html = render(&example()).unwrap();
    assert!(html.contains(r#"data-nav="floating""#));
    assert!(html.contains(r#"<nav class="toc" aria-label="Contents" data-toc>"#));
    assert!(html.contains(r#"data-toc-pin aria-pressed="false" hidden>Pin</button>"#));
    assert!(html.contains("localStorage.getItem('explainer-nav')"));
    assert!(!html.contains("section-number"));
}

#[test]
fn fonts_are_embedded() {
    let html = render(&example()).unwrap();
    assert!(html.contains(r#"font-family:"Space Grotesk""#));
    assert!(html.contains("src:url(data:font/woff2;base64,"));
    assert!(!html.contains("fonts.googleapis.com"));
}

#[test]
fn arrows_get_one_head_per_paint() {
    let mut block = sketch_block();
    block["panels"][1]["elements"] = json!([
        {"shape": "arrow", "points": [[0, 0], [50, 0]]},
        {"shape": "arrow", "points": [[0, 10], [50, 10]], "both": true},
        {"shape": "arrow", "points": [[0, 20], [50, 20]], "paint": "route"}
    ]);
    let html = render(&with_block(block)).unwrap();
    assert_eq!(check(&html), Vec::<String>::new());
    assert_eq!(
        html.matches("<marker id=").count(),
        2,
        "connector and route"
    );
    assert!(
        html.contains(
            r#"class="sk-connector sk-open" marker-end="url(#block-3-p1-ah-connector)"/>"#
        )
    );
    assert!(html.contains(r#"marker-start="url(#block-3-p1-ah-connector)""#));
    assert!(html.contains(r#"class="sk-ah sk-sw-route""#));
    let mut short = sketch_block();
    short["panels"][1]["elements"] = json!([{"shape": "arrow", "points": [[0, 0]]}]);
    assert!(error(&with_block(short)).contains("expected 2"));
}

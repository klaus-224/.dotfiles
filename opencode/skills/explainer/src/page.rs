//! Render an explanation document, or a single diagram, to one HTML page.
//! CSS and scripts are embedded. A page with a diagram also loads Mermaid
//! from a pinned CDN address; without a network it shows the diagram source.

use std::fmt::Write as _;
use std::sync::LazyLock;

use arch_diagram as architecture;
use flow_diagram::{self as mermaid, Diagram, MERMAID_INTEGRITY, MERMAID_URL};
use highlight::{display_name, highlight, language};
use markup::field::{TEXT_LIMIT, count, sentences, text, unnumbered};
use markup::{Inline, Result, compiled, esc, inline, invalid, link_url, nobr, prose, web_url};
use sketch::tag;

use crate::input::{Block, Card, Document, Step};

const PAGE: &str = include_str!("../assets/page.html");
const DIAGRAM_PAGE: &str = include_str!("../assets/diagram.html");
const ARCHITECTURE_PAGE: &str = include_str!("../assets/architecture.html");
const STYLE: &str = include_str!("../assets/style.css");
const INTERACTION: &str = include_str!("../assets/interaction.js");
const MAX_DEPTH: usize = 6;

/// The stylesheet after the shared fonts and colour tokens. The sketch rules
/// come before the page rules, so the print rules can override their tokens.
fn style() -> String {
    format!("{}{}{STYLE}", page_theme::css(), sketch::STYLE)
}

static LANG: LazyLock<Option<regex::Regex>> =
    LazyLock::new(|| regex::Regex::new(r"^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$").ok());

/// Fill `$name` placeholders in one pass, so a value that contains `$` is
/// never read as a placeholder. `$$` is a literal dollar sign.
fn substitute(template: &str, values: &[(&str, &str)]) -> Result<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find('$') {
        let (before, after) = rest.split_at(at);
        out.push_str(before);
        let after = after.get(1..).unwrap_or_default();
        if let Some(after) = after.strip_prefix('$') {
            out.push('$');
            rest = after;
            continue;
        }
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let (name, after) = after.split_at(end);
        let value = values
            .iter()
            .find(|(key, _)| *key == name)
            .ok_or_else(|| invalid(format!("template: unknown placeholder ${name}")))?;
        out.push_str(value.1);
        rest = after;
    }
    out.push_str(rest);
    Ok(out)
}

/// The page's scripts. With diagrams, the page loads Mermaid and first keeps
/// a copy of its own HTML so "Save page" can write the edited diagrams into
/// a fresh copy.
fn scripts(with_diagrams: bool) -> (String, String) {
    if with_diagrams {
        (
            format!(
                r#"<script src="{MERMAID_URL}" integrity="{MERMAID_INTEGRITY}" crossorigin="anonymous"></script>"#
            ),
            format!(
                "const explainerPristine = document.documentElement.outerHTML;\n{INTERACTION}\n{}",
                mermaid::SCRIPT
            ),
        )
    } else {
        (String::new(), INTERACTION.to_owned())
    }
}

fn code_block(
    source: &str,
    lang: Option<&str>,
    file: Option<&str>,
    url: Option<&str>,
) -> Result<String> {
    let source = text(source, "code", TEXT_LIMIT)?;
    let lang = lang.map(language).transpose()?.flatten();
    if url.is_some() && file.is_none() {
        return Err(invalid("code.url: also give file, the label for the link"));
    }
    let mut head = String::new();
    if let Some(file) = file {
        let mut name = format!("<code>{}</code>", esc(text(file, "code.file", 300)?));
        if let Some(url) = url {
            name = format!(r#"<a href="{}">{name}</a>"#, link_url(url, "code.url")?);
        }
        let _ = write!(head, r#"<span class="code-file">{name}</span>"#);
    }
    if let Some(lang) = lang {
        let _ = write!(
            head,
            r#"<span class="code-lang">{}</span>"#,
            display_name(lang)
        );
    }
    let label = file.map_or_else(
        || "Code example".to_owned(),
        |f| format!("Code: {}", esc(f)),
    );
    let class = lang.map_or_else(String::new, |l| format!(r#" class="language-{l}""#));
    let pre = format!(
        r#"<pre tabindex="0" aria-label="{label}"><code{class}>{}</code></pre>"#,
        highlight(source, lang)?
    );
    if head.is_empty() {
        return Ok(pre);
    }
    Ok(format!(
        r#"<div class="code-block"><div class="code-head">{head}</div>{pre}</div>"#
    ))
}

/// A table cell: short code such as `citation-pages.sh` would otherwise
/// break at its hyphen.
fn cell(value: &str) -> Result<String> {
    inline(
        value,
        "table cell",
        Inline {
            plain: nobr,
            nowrap: 30,
            ..Inline::default()
        },
    )
}

fn table(caption: &str, headers: &[String], rows: &[Vec<String>]) -> Result<String> {
    let caption = esc(text(caption, "table.caption", TEXT_LIMIT)?);
    let headers = count(headers, "table.headers", 1, 12)?;
    let head = headers
        .iter()
        .map(|h| {
            Ok(format!(
                r#"<th scope="col">{}</th>"#,
                esc(text(h, "table header", TEXT_LIMIT)?)
            ))
        })
        .collect::<Result<String>>()?;
    let body = count(rows, "table.rows", 1, 100)?
        .iter()
        .map(|row| {
            let cells = count(row, "table row", headers.len(), headers.len())?
                .iter()
                .map(|c| Ok(format!("<td>{}</td>", cell(c)?)))
                .collect::<Result<String>>()?;
            Ok(format!("<tr>{cells}</tr>"))
        })
        .collect::<Result<String>>()?;
    Ok(format!(
        r#"<div class="overflow" tabindex="0" role="region" aria-label="{caption}"><table><caption>{caption}</caption><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>"#
    ))
}

/// A walkthrough. Every step is in the HTML; the script shows one at a time.
fn steps(title: &str, items: &[Step], uid: &str) -> Result<String> {
    let title = esc(text(title, "steps.title", TEXT_LIMIT)?);
    let items = count(items, "steps.items", 1, 20)?
        .iter()
        .zip(1_usize..)
        .map(|(item, index)| {
            unnumbered(&item.title, "step.title")?;
            Ok(format!(
                r#"<li value="{index}"><h4>{}</h4><p>{}</p></li>"#,
                esc(text(&item.title, "step.title", TEXT_LIMIT)?),
                prose(&item.text, "step.text")?
            ))
        })
        .collect::<Result<String>>()?;
    Ok(format!(
        concat!(
            r#"<div class="walkthrough" aria-labelledby="{uid}-title">"#,
            r#"<h3 id="{uid}-title">{title}</h3><div class="step-controls" hidden>"#,
            r#"<button type="button" data-prev aria-controls="{uid}-steps">Previous</button>"#,
            r#"<span role="status" aria-live="polite" aria-atomic="true"></span>"#,
            r#"<button type="button" data-next aria-controls="{uid}-steps">Next</button>"#,
            r#"<button type="button" data-all aria-pressed="false" aria-controls="{uid}-steps">Show all steps</button>"#,
            r#"</div><ol id="{uid}-steps">{items}</ol></div>"#
        ),
        uid = uid,
        title = title,
        items = items
    ))
}

/// Cards side by side, such as a before and after comparison.
fn cards(items: &[Card]) -> Result<String> {
    let items = count(items, "cards.items", 1, 4)?
        .iter()
        .map(|card| {
            let title = card.title.as_deref().map_or_else(
                || Ok(String::new()),
                |t| {
                    Ok::<_, markup::Error>(format!("<h3>{}</h3>", esc(text(t, "card.title", 200)?)))
                },
            )?;
            let code = card.code.as_deref().map_or_else(
                || Ok(String::new()),
                |c| {
                    Ok::<_, markup::Error>(format!(
                        r#"<p class="card-code"><code>{}</code></p>"#,
                        esc(text(c, "card.code", 300)?)
                    ))
                },
            )?;
            Ok(format!(
                r#"<div class="card">{}{title}{code}<p>{}</p></div>"#,
                tag(card.tag.as_deref(), card.tone, "card.tag")?,
                prose(&card.text, "card.text")?
            ))
        })
        .collect::<Result<String>>()?;
    Ok(format!(r#"<div class="cards">{items}</div>"#))
}

/// A short chain of stages, read left to right.
fn chain(items: &[Step]) -> Result<String> {
    let items = count(items, "chain.items", 2, 8)?
        .iter()
        .map(|item| {
            Ok(format!(
                r"<li><b>{}</b>{}</li>",
                esc(text(&item.title, "chain.title", 200)?),
                prose(&item.text, "chain.text")?
            ))
        })
        .collect::<Result<String>>()?;
    Ok(format!(r#"<ol class="chain">{items}</ol>"#))
}

struct Renderer {
    sources: usize,
    serial: usize,
    diagrams: usize,
    architectures: usize,
}

impl Renderer {
    fn blocks(&mut self, blocks: &[Block], depth: usize) -> Result<String> {
        if depth > MAX_DEPTH {
            return Err(invalid("blocks: too many nested disclosures"));
        }
        count(blocks, "blocks", 1, 100)?
            .iter()
            .map(|block| self.block(block, depth))
            .collect()
    }

    fn uid(&mut self) -> String {
        self.serial = self.serial.saturating_add(1);
        format!("block-{}", self.serial)
    }

    fn block(&mut self, block: &Block, depth: usize) -> Result<String> {
        let uid = self.uid();
        let mut content = match block {
            Block::P { text, .. } => format!("<p>{}</p>", prose(text, "paragraph")?),
            Block::List { items, .. } => {
                let items = count(items, "list.items", 1, 100)?
                    .iter()
                    .map(|item| Ok(format!("<li>{}</li>", prose(item, "list item")?)))
                    .collect::<Result<String>>()?;
                format!("<ul>{items}</ul>")
            }
            Block::Code {
                text,
                lang,
                file,
                url,
                ..
            } => code_block(text, lang.as_deref(), file.as_deref(), url.as_deref())?,
            Block::Table {
                caption,
                headers,
                rows,
                ..
            } => table(caption, headers, rows)?,
            Block::Diagram { data, caption, .. } => {
                let caption = prose(caption, "diagram caption")?;
                let checked = mermaid::check(data)?;
                self.diagrams = self.diagrams.saturating_add(1);
                mermaid::figure(&checked, Some(&caption), &uid)
            }
            Block::Architecture { data, caption, .. } => {
                let caption = prose(caption, "architecture caption")?;
                let model = architecture::resolve(data, architecture::Use::Block)?;
                self.architectures = self.architectures.saturating_add(1);
                // Section titles are h2, so the diagram's explanation is h3.
                architecture::figure(
                    &model,
                    architecture::Placement {
                        id: &uid,
                        level: 3,
                        caption: Some(&caption),
                    },
                )?
            }
            Block::Details {
                summary, blocks, ..
            } => {
                let summary = inline(
                    summary,
                    "details.summary",
                    Inline {
                        links: false,
                        ..Inline::default()
                    },
                )?;
                let inner = self.blocks(blocks, depth.saturating_add(1))?;
                format!("<details><summary>{summary}</summary>{inner}</details>")
            }
            Block::Steps { title, items, .. } => steps(title, items, &uid)?,
            Block::Sketch {
                caption,
                panels,
                legend,
                defs,
                ..
            } => sketch::sketch(caption, panels, legend, defs, &uid)?,
            Block::Cards { items, .. } => cards(items)?,
            Block::Chain { items, .. } => chain(items)?,
            Block::Note { text, .. } => {
                format!(r#"<p class="note">{}</p>"#, prose(text, "note")?)
            }
        };
        let citations = count(block.cite(), "cite", 0, self.sources)?;
        if !citations.is_empty() {
            let links = citations
                .iter()
                .map(|&n| {
                    if (1..=self.sources).contains(&n) {
                        Ok(format!(
                            r##"<a href="#source-{n}" aria-label="Source {n}">[{n}]</a>"##
                        ))
                    } else {
                        Err(invalid(
                            "cite: use 1-based source numbers from the document sources list",
                        ))
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            let _ = write!(
                content,
                r#"<p class="citations">Sources: {}</p>"#,
                links.join(" ")
            );
        }
        Ok(content)
    }
}

/// Render an explanation document from its JSON.
///
/// # Errors
/// The JSON does not match the document format, or a field breaks a rule.
pub fn render_document(json: &str) -> Result<String> {
    let data: Document = serde_json::from_str(json)?;
    let title = esc(text(&data.title, "title", 200)?);
    let summary = inline(
        &data.summary,
        "summary",
        Inline {
            limit: 300,
            ..Inline::default()
        },
    )?;
    if sentences(&data.summary) > 2 {
        return Err(invalid(
            "summary: at most 2 sentences; put the detail in the first section",
        ));
    }
    let lang = data.lang.as_deref().unwrap_or("en");
    if !compiled(&LANG, "language tag")?.is_match(lang) {
        return Err(invalid("lang: expected a language tag such as en or en-CA"));
    }
    let sources = count(&data.sources, "sources", 0, 100)?;
    let source_items = sources
        .iter()
        .zip(1_usize..)
        .map(|(source, index)| {
            Ok(format!(
                r#"<li id="source-{index}"><a href="{}">{}</a></li>"#,
                web_url(&source.url, "source URL")?,
                esc(text(&source.label, "source.label", TEXT_LIMIT)?)
            ))
        })
        .collect::<Result<String>>()?;
    let mut renderer = Renderer {
        sources: sources.len(),
        serial: 0,
        diagrams: 0,
        architectures: 0,
    };
    let mut nav = String::new();
    let mut content = String::new();
    for (section, index) in count(&data.sections, "sections", 1, 30)?
        .iter()
        .zip(1_usize..)
    {
        let heading = esc(text(&section.title, "section.title", 200)?);
        let blocks = renderer.blocks(&section.blocks, 0)?;
        let _ = write!(
            nav,
            r##"<li><a href="#section-{index}">{heading}</a></li>"##
        );
        let _ = write!(
            content,
            r#"<section id="section-{index}"><h2>{heading}</h2>{blocks}</section>"#
        );
    }
    let sources_html = if sources.is_empty() {
        String::new()
    } else {
        format!(
            r#"<section id="sources"><h2>Sources</h2><ol class="sources">{source_items}</ol></section>"#
        )
    };
    let eyebrow = esc(text(
        data.eyebrow.as_deref().unwrap_or("A clear explanation"),
        "eyebrow",
        100,
    )?);
    let (mermaid, mut script) = scripts(renderer.diagrams > 0);
    let mut css = style();
    if renderer.architectures > 0 {
        css = format!("{css}\n{}", architecture::STYLE);
        script = format!("{script}\n{}", architecture::SCRIPT);
    }
    substitute(
        PAGE,
        &[
            ("lang", lang),
            ("title", &title),
            ("summary", &summary),
            ("eyebrow", &eyebrow),
            ("css", &css),
            ("nav", &nav),
            ("content", &content),
            ("sources", &sources_html),
            ("mermaid", &mermaid),
            ("script", &script),
        ],
    )
}

/// Render one diagram from its JSON as a standalone interactive page.
///
/// # Errors
/// The JSON does not match the diagram format, or a field breaks a rule.
pub fn render_diagram_page(json: &str) -> Result<String> {
    let data: Diagram = serde_json::from_str(json)?;
    let checked = mermaid::check(&data)?;
    let figure = mermaid::figure(&checked, None, "diagram");
    let (mermaid, script) = scripts(true);
    substitute(
        DIAGRAM_PAGE,
        &[
            ("lang", "en"),
            ("title", &esc(checked.title)),
            ("summary", &esc(checked.description)),
            ("eyebrow", "Diagram"),
            ("css", &style()),
            ("content", &figure),
            ("mermaid", &mermaid),
            ("script", &script),
        ],
    )
}

/// Render an architecture diagram from its JSON as a standalone interactive
/// page. Everything is embedded; the page needs no network.
///
/// # Errors
/// The JSON does not match the architecture format, or a field breaks a rule.
pub fn render_architecture_page(json: &str) -> Result<String> {
    let model = architecture::check(json)?;
    let figure = architecture::figure(&model, architecture::Placement::PAGE)?;
    let css = format!("{}\n{}", style(), architecture::STYLE);
    let script = format!("{INTERACTION}\n{}", architecture::SCRIPT);
    substitute(
        ARCHITECTURE_PAGE,
        &[
            ("lang", &model.lang),
            ("title", &esc(&model.title)),
            ("summary", &model.summary),
            ("css", &css),
            ("content", &figure),
            ("script", &script),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitute_is_single_pass() {
        let out = substitute("a $x $$ $y.", &[("x", "$y"), ("y", "2")]).unwrap();
        assert_eq!(out, "a $y $ 2.");
        assert!(substitute("$nope", &[]).is_err());
    }

    #[test]
    fn diagram_page_loads_pinned_mermaid_with_integrity() {
        let json =
            r#"{"type":"flow","title":"T","description":"D","nodes":[{"id":"a","label":"A"}]}"#;
        let html = render_diagram_page(json).unwrap();
        assert!(html.contains(&format!(
            r#"<script src="{MERMAID_URL}" integrity="{MERMAID_INTEGRITY}" crossorigin="anonymous"></script>"#
        )));
        assert!(MERMAID_URL.contains("mermaid@12.3.0/"));
    }

    #[test]
    fn page_without_diagrams_omits_mermaid() {
        let json = r#"{"title":"T","summary":"S","sections":[{"title":"A","blocks":[{"type":"p","text":"x"}]}]}"#;
        let html = render_document(json).unwrap();
        assert!(!html.contains("explainerPristine"));
        assert!(!html.contains("mermaid"));
    }
}

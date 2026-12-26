//! Static checks on a generated page: landmarks, IDs, local references,
//! accessible names, and assets loaded from elsewhere. Not a full HTML
//! validator or accessibility audit, and it does not inspect layout. The one
//! allowed outside asset is the pinned Mermaid script, with its integrity hash.

use std::collections::{BTreeSet, HashMap};

use scraper::node::Node;
use scraper::{ElementRef, Html};

use flow_diagram::{MERMAID_INTEGRITY, MERMAID_URL};

/// Every problem found in `html`. An empty list means the page passed.
pub fn check(html: &str) -> Vec<String> {
    let document = Html::parse_document(html);
    let mut errors = Vec::new();
    let mut tags: HashMap<String, usize> = HashMap::new();
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut references = BTreeSet::new();
    let mut titles = Vec::new();
    let mut viewport = false;
    let doctype = document.tree.root().children().any(
        |node| matches!(node.value(), Node::Doctype(d) if d.name().eq_ignore_ascii_case("html")),
    );

    for node in document.tree.root().descendants() {
        let Some(element) = ElementRef::wrap(node) else {
            continue;
        };
        let el = element.value();
        let tag = el.name();
        let attr = |name: &str| el.attr(name).unwrap_or_default();
        let seen = tags.entry(tag.to_owned()).or_default();
        *seen = seen.saturating_add(1);
        if !attr("id").is_empty() {
            let seen = ids.entry(attr("id").to_owned()).or_default();
            *seen = seen.saturating_add(1);
        }
        if tag == "html" && attr("lang").is_empty() {
            errors.push("Missing document language".to_owned());
        }
        let in_svg = node
            .ancestors()
            .any(|a| a.value().as_element().is_some_and(|e| e.name() == "svg"));
        if tag == "title" && !in_svg {
            titles.push(element.text().collect::<String>());
        }
        if tag == "meta" && attr("name") == "viewport" {
            viewport = attr("content").contains("width=device-width");
        }
        for key in [
            "aria-labelledby",
            "aria-describedby",
            "aria-controls",
            "for",
        ] {
            references.extend(attr(key).split_whitespace().map(str::to_owned));
        }
        if tag == "a"
            && let Some(target) = attr("href").strip_prefix('#')
        {
            references.insert(target.to_owned());
        }
        if tag == "img" && el.attr("alt").is_none() {
            errors.push("Image missing alt text".to_owned());
        }
        if tag == "svg" && (attr("role") != "img" || attr("aria-labelledby").is_empty()) {
            errors.push("SVG missing accessible name".to_owned());
        }
        if loads_elsewhere(tag, attr("src"), attr("integrity")) {
            errors.push(format!("{tag} depends on a separate resource"));
        }
        if tag == "link" && attr("rel") == "stylesheet" {
            errors.push("Stylesheet is not embedded".to_owned());
        }
    }

    for tag in ["html", "head", "body", "main", "h1"] {
        let found = tags.get(tag).copied().unwrap_or_default();
        if found != 1 {
            errors.push(format!("Expected one {tag}; found {found}"));
        }
    }
    if !doctype {
        errors.push("Missing HTML doctype".to_owned());
    }
    if titles.len() != 1 || titles.iter().all(|t| t.trim().is_empty()) {
        errors.push("Missing title text".to_owned());
    }
    if !viewport {
        errors.push("Missing responsive viewport".to_owned());
    }
    let mut duplicates: Vec<_> = ids
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(id, _)| id)
        .collect();
    duplicates.sort();
    errors.extend(
        duplicates
            .into_iter()
            .map(|id| format!("Duplicate ID: {id}")),
    );
    errors.extend(
        references
            .into_iter()
            .filter(|id| !ids.contains_key(id))
            .map(|id| format!("Unresolved reference: {id}")),
    );
    errors
}

/// Whether an element loads a file from outside the page. The pinned Mermaid
/// script with its integrity hash is allowed.
fn loads_elsewhere(tag: &str, src: &str, integrity: &str) -> bool {
    let fetches = matches!(
        tag,
        "script" | "img" | "iframe" | "video" | "audio" | "source"
    );
    let mermaid = tag == "script" && src == MERMAID_URL && integrity == MERMAID_INTEGRITY;
    fetches && !src.is_empty() && !src.starts_with("data:") && !mermaid
}

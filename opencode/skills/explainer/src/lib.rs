//! Render explanation JSON to one HTML page, with syntax-highlighted code,
//! interactive Mermaid and architecture diagrams, and sketches. The diagram,
//! sketch and highlighting crates draw the blocks; this crate lays out the
//! page. Used by the `explainer` Claude skill.

mod check;
mod input;
mod page;

pub use check::check;
pub use markup::{Error, Result};
pub use page::{render_architecture_page, render_diagram_page, render_document};

#[cfg(test)]
mod tests;

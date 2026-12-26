//! The JSON input format, and checks on its text fields.
//!
//! Unknown fields are errors, so a misspelled field does not silently
//! disappear. See `explainer schema page` for the format.

use std::collections::BTreeMap;

use serde::Deserialize;

use arch_diagram::spec::Spec;
use flow_diagram::Diagram;
use sketch::{Element, LegendItem, Panel, Tone};

/// A whole explanation page.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub title: String,
    pub summary: String,
    pub sections: Vec<Section>,
    pub eyebrow: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub sources: Vec<Source>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub title: String,
    pub blocks: Vec<Block>,
}

/// One block of content. Every block accepts `cite`: 1-based numbers of
/// entries in the document's `sources`.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Block {
    P {
        text: String,
        #[serde(default)]
        cite: Vec<usize>,
    },
    List {
        items: Vec<String>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Table {
        caption: String,
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Code {
        text: String,
        lang: Option<String>,
        file: Option<String>,
        url: Option<String>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Diagram {
        data: Diagram,
        caption: String,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Architecture {
        data: Box<Spec>,
        caption: String,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Details {
        summary: String,
        blocks: Vec<Self>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Steps {
        title: String,
        items: Vec<Step>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Sketch {
        caption: String,
        panels: Vec<Panel>,
        #[serde(default)]
        legend: Vec<LegendItem>,
        #[serde(default)]
        defs: BTreeMap<String, Vec<Element>>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Cards {
        items: Vec<Card>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Chain {
        items: Vec<Step>,
        #[serde(default)]
        cite: Vec<usize>,
    },
    Note {
        text: String,
        #[serde(default)]
        cite: Vec<usize>,
    },
}

impl Block {
    pub fn cite(&self) -> &[usize] {
        match self {
            Self::P { cite, .. }
            | Self::List { cite, .. }
            | Self::Table { cite, .. }
            | Self::Code { cite, .. }
            | Self::Diagram { cite, .. }
            | Self::Architecture { cite, .. }
            | Self::Details { cite, .. }
            | Self::Steps { cite, .. }
            | Self::Sketch { cite, .. }
            | Self::Cards { cite, .. }
            | Self::Chain { cite, .. }
            | Self::Note { cite, .. } => cite,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: String,
    pub text: String,
}

/// One card in a side-by-side comparison.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub tag: Option<String>,
    #[serde(default)]
    pub tone: Tone,
    pub title: Option<String>,
    pub code: Option<String>,
    pub text: String,
}

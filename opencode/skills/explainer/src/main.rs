//! Render explanation JSON to one HTML page, render one diagram as its own
//! interactive page, or check a generated page.
//!
//! Usage: explainer page <input.json> --output <page.html> [--overwrite]
//!        explainer diagram <diagram.json> --output <page.html> [--overwrite]
//!        explainer architecture <spec.json> --output <page.html> [--overwrite]
//!        explainer check <page.html>
//!        explainer schema [--example]
//!
//! The block formats belong to their crates: `flow-diagram schema`,
//! `arch-diagram schema` and `sketch schema` print them.
//!
//! Exit codes: 0 success; 1 the checker found problems; 2 bad input or a
//! file error.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use color_eyre::Result;
use color_eyre::eyre::bail;
use proc_util::render::{BAD_INPUT, render_file, report};

#[derive(Parser)]
#[command(about = "Render explanation JSON and diagrams to self-contained HTML pages")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Render an explanation document to one HTML page
    Page(Io),
    /// Render one diagram (`flow-diagram schema`) as an interactive HTML page.
    /// For Mermaid source, run `flow-diagram mermaid`
    Diagram(Io),
    /// Render an architecture spec (`arch-diagram schema`) as an interactive
    /// HTML page. For its Markdown description, run `arch-diagram markdown`
    Architecture(Io),
    /// Check a generated page's structure and local references
    Check {
        /// HTML file to check
        file: PathBuf,
    },
    /// Print the reference for the page format, or a complete example page
    Schema {
        /// Print a complete example input instead of the reference
        #[arg(long)]
        example: bool,
    },
}

#[derive(Args)]
struct Io {
    /// UTF-8 JSON input file
    input: PathBuf,
    /// Output HTML file. Parent folders are created.
    #[arg(long)]
    output: PathBuf,
    /// Replace the output file if it exists
    #[arg(long)]
    overwrite: bool,
}

impl Io {
    /// Refuse an output that another binary writes, and say which.
    fn html(&self, other: &[(&str, &str)]) -> Result<()> {
        let extension = self.output.extension().and_then(|e| e.to_str());
        for (ext, command) in other {
            if extension == Some(*ext) {
                bail!("explainer writes HTML; for a .{ext} file, run `{command}`");
            }
        }
        Ok(())
    }

    fn render(
        &self,
        other: &[(&str, &str)],
        render: impl FnOnce(&str) -> explainer::Result<String>,
    ) -> ExitCode {
        report(
            self.html(other)
                .and_then(|()| render_file(&self.input, &self.output, self.overwrite, render)),
        )
    }
}

fn main() -> Result<ExitCode> {
    color_eyre::install()?;
    Ok(match Cli::parse().command {
        Cmd::Page(io) => io.render(&[], explainer::render_document),
        Cmd::Diagram(io) => io.render(
            &[
                ("mmd", "flow-diagram mermaid"),
                ("mermaid", "flow-diagram mermaid"),
            ],
            explainer::render_diagram_page,
        ),
        Cmd::Architecture(io) => io.render(
            &[("md", "arch-diagram markdown")],
            explainer::render_architecture_page,
        ),
        Cmd::Check { file } => check(&file),
        Cmd::Schema { example } => {
            print!(
                "{}",
                if example {
                    include_str!("../schema/examples/page.json")
                } else {
                    include_str!("../schema/page.md")
                }
            );
            ExitCode::SUCCESS
        }
    })
}

fn check(file: &Path) -> ExitCode {
    let html = match fs::read_to_string(file) {
        Ok(html) => html,
        Err(error) => {
            eprintln!("error: cannot read {}: {error}", file.display());
            return ExitCode::from(BAD_INPUT);
        }
    };
    let problems = explainer::check(&html);
    if problems.is_empty() {
        println!(
            "PASS: basic structure, local references, and embedded resource checks. Inspect layout in a browser."
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("{}", problems.join("\n"));
        ExitCode::FAILURE
    }
}

//! The command line: output paths, refusing to overwrite, and exit codes.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/schema/examples");

/// An example input that belongs to one of the block crates.
fn examples(krate: &str, file: &str) -> String {
    format!(
        "{}/../../crates/{krate}/schema/examples/{file}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn run(dir: &Path, args: &[&str]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_explainer"))
        .args(args)
        .current_dir(dir)
        .output()
}

#[test]
fn renders_outside_the_skill_folder_and_keeps_existing_output() {
    let dir = tempfile::Builder::new()
        .prefix("explainer test ")
        .tempdir()
        .unwrap();
    let input = format!("{EXAMPLES}/page.json");
    let output = dir.path().join("sub folder/result.html");
    let output = output.to_str().unwrap();
    let args = ["page", input.as_str(), "--output", output];

    let first = run(dir.path(), &args).unwrap();
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        String::from_utf8_lossy(&first.stdout)
            .trim()
            .ends_with("result.html")
    );
    let original = fs::read(output).unwrap();

    let again = run(dir.path(), &args).unwrap();
    assert_eq!(again.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&again.stderr).contains("--overwrite"));
    assert_eq!(fs::read(output).unwrap(), original);

    let replaced = run(dir.path(), &[&args[..], &["--overwrite"]].concat()).unwrap();
    assert_eq!(replaced.status.code(), Some(0));

    let checked = run(dir.path(), &["check", output]).unwrap();
    assert_eq!(
        checked.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

#[test]
fn rejects_input_output_collision() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.json");
    fs::copy(format!("{EXAMPLES}/page.json"), &input).unwrap();
    let original = fs::read(&input).unwrap();
    let path = input.to_str().unwrap();
    let result = run(dir.path(), &["page", path, "--output", path, "--overwrite"]).unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(fs::read(&input).unwrap(), original);
}

#[test]
fn diagram_and_architecture_write_pages_and_point_elsewhere_for_source() {
    let dir = tempfile::tempdir().unwrap();
    let diagram = examples("flow-diagram", "diagram.json");
    let page = run(dir.path(), &["diagram", &diagram, "--output", "d.html"]).unwrap();
    assert_eq!(page.status.code(), Some(0));
    assert!(
        fs::read_to_string(dir.path().join("d.html"))
            .unwrap()
            .contains("data-diagram")
    );
    let source = run(dir.path(), &["diagram", &diagram, "--output", "d.mmd"]).unwrap();
    assert_eq!(source.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&source.stderr).contains("flow-diagram mermaid"));
    assert!(!dir.path().join("d.mmd").exists());

    let spec = examples("arch-diagram", "architecture.json");
    let page = run(dir.path(), &["architecture", &spec, "--output", "a.html"]).unwrap();
    assert_eq!(
        page.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&page.stderr)
    );
    assert!(
        fs::read_to_string(dir.path().join("a.html"))
            .unwrap()
            .contains("data-arch")
    );
    let checked = run(dir.path(), &["check", "a.html"]).unwrap();
    assert_eq!(
        checked.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let md = run(dir.path(), &["architecture", &spec, "--output", "a.md"]).unwrap();
    assert_eq!(md.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&md.stderr).contains("arch-diagram markdown"));
}

#[test]
fn invalid_input_exits_2_and_checker_findings_exit_1() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("bad.json"), "{\"title\": 1}").unwrap();
    let bad = run(dir.path(), &["page", "bad.json", "--output", "out.html"]).unwrap();
    assert_eq!(bad.status.code(), Some(2));
    assert!(!dir.path().join("out.html").exists());
    fs::write(dir.path().join("page.html"), "<p>no structure</p>").unwrap();
    assert_eq!(
        run(dir.path(), &["check", "page.html"])
            .unwrap()
            .status
            .code(),
        Some(1)
    );
    assert_eq!(
        run(dir.path(), &["check", "missing.html"])
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn schema_prints_the_page_reference_and_a_renderable_example() {
    let dir = tempfile::tempdir().unwrap();
    let reference = run(dir.path(), &["schema"]).unwrap();
    assert_eq!(reference.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&reference.stdout).starts_with("# Page input"));

    let example = run(dir.path(), &["schema", "--example"]).unwrap();
    assert_eq!(example.status.code(), Some(0));
    let input = dir.path().join("page.json");
    fs::write(&input, &example.stdout).unwrap();
    let rendered = run(
        dir.path(),
        &["page", input.to_str().unwrap(), "--output", "page.html"],
    )
    .unwrap();
    assert_eq!(
        rendered.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&rendered.stderr)
    );
}

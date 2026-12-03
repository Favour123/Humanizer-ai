use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn humanizer_cmd() -> Command {
    Command::cargo_bin("humanizer").expect("humanizer binary exists")
}

#[test]
fn cli_version_prints_package_version() {
    humanizer_cmd()
        .arg("version")
        .assert()
        .success()
        .stdout(predicate::str::contains("humanizer 0.1.0"));
}

#[test]
fn cli_config_init_and_refuses_overwrite_without_force() {
    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("humanizer.toml");

    humanizer_cmd()
        .args(["config", "init", "--output", cfg_path.to_str().unwrap()])
        .assert()
        .success();
    assert!(cfg_path.exists());

    // Second run without --force must fail cleanly rather than overwriting.
    humanizer_cmd()
        .args(["config", "init", "--output", cfg_path.to_str().unwrap()])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Refusing to overwrite"));

    // Validate the generated configuration.
    humanizer_cmd()
        .args(["config", "validate", cfg_path.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));
}

#[test]
fn cli_analyze_json_and_stdin() {
    let input = "In today's fast-paced world, utilization of tools matters. I hope this helps!";
    humanizer_cmd()
        .args(["analyze", "--format", "json"])
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"generic_introduction\""))
        .stdout(predicate::str::contains("\"chatbot_framing\""));
}

#[test]
fn cli_academic_file_input_and_output_preserves_safety() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("paper.md");
    let output_path = dir.path().join("paper_out.md");

    fs::write(
        &input_path,
        "John's research shows it's been validated (Smith, 2024), and the team can't ignore 15% drift.",
    )
    .unwrap();

    humanizer_cmd()
        .args([
            "academic",
            input_path.to_str().unwrap(),
            "--output",
            output_path.to_str().unwrap(),
            "--seed",
            "42",
        ])
        .assert()
        .success();

    let out = fs::read_to_string(&output_path).unwrap();
    assert!(out.contains("John's research"));
    assert!(out.contains("it has been validated"));
    assert!(out.contains("(Smith, 2024)"));
    assert!(out.contains("cannot ignore 15% drift"));
}

#[test]
fn cli_humanize_professional_conversational_and_check() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("note.txt");
    fs::write(
        &input_path,
        "Please be advised that utilization of the aforementioned methodology helps.",
    )
    .unwrap();

    humanizer_cmd()
        .args([
            "humanize",
            input_path.to_str().unwrap(),
            "--style",
            "professional",
            "--seed",
            "42",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Using this method"));

    humanizer_cmd()
        .args(["check", input_path.to_str().unwrap(), "--format", "markdown"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Writing Quality Report"))
        .stdout(predicate::str::contains("NOT a scientifically validated authorship"));
}

#[test]
fn cli_batch_recursive_directory_processing() {
    let dir = tempdir().unwrap();
    let sub = dir.path().join("docs");
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&sub).unwrap();
    fs::write(sub.join("a.md"), "In order to test, we utilize Rust.").unwrap();
    fs::write(sub.join("b.txt"), "Due to the fact that it works, we ship it.").unwrap();

    humanizer_cmd()
        .args([
            "humanize",
            sub.to_str().unwrap(),
            "--recursive",
            "--style",
            "general",
            "--output",
            out_dir.to_str().unwrap(),
        ])
        .assert()
        .success();

    let a_out = fs::read_to_string(out_dir.join("a.md")).unwrap();
    let b_out = fs::read_to_string(out_dir.join("b.txt")).unwrap();
    assert!(a_out.contains("To test, we use Rust."));
    assert!(b_out.contains("Because it works, we ship it."));
}

#[test]
fn cli_reports_error_on_missing_file() {
    humanizer_cmd()
        .args(["analyze", "definitely_nonexistent_file_12345.txt"])
        .assert()
        .failure();
}

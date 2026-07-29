use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("definitions")
        .join(name)
}

fn run_validator(path: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_validate-definitions"));
    if let Some(path) = path {
        command.arg(path);
    }
    command.output().expect("validator starts")
}

#[test]
fn validator_accepts_the_built_in_and_minimal_catalogs_without_writing_fixture() {
    let built_in = run_validator(None);
    assert!(built_in.status.success());
    assert_eq!(
        String::from_utf8_lossy(&built_in.stdout).trim(),
        "Definition catalog valid: schemaVersion=1 agents=4"
    );
    assert!(built_in.stderr.is_empty());

    let path = fixture("valid-minimal.json");
    let metadata_before = fs::metadata(&path).expect("fixture metadata readable");
    let before = fs::read(&path).expect("fixture readable");
    let valid = run_validator(Some(&path));
    let after = fs::read(&path).expect("fixture remains readable");
    let metadata_after = fs::metadata(&path).expect("fixture metadata remains readable");

    assert!(valid.status.success());
    assert_eq!(before, after, "validator must not modify its input");
    assert_eq!(metadata_before.len(), metadata_after.len());
    assert_eq!(
        metadata_before.modified().expect("modified time"),
        metadata_after.modified().expect("modified time"),
        "validator must not touch its input"
    );
    assert_eq!(
        String::from_utf8_lossy(&valid.stdout).trim(),
        "Definition catalog valid: schemaVersion=1 agents=1"
    );
    assert!(valid.stderr.is_empty());
}

#[test]
fn validator_rejects_invalid_fixtures_with_safe_stable_messages() {
    for (name, expected) in [
        (
            "duplicate-id.json",
            "agent definition 1 duplicates an earlier id",
        ),
        (
            "unknown-field.json",
            "catalog JSON does not match the versioned structure",
        ),
        (
            "dangerous-path.json",
            "agent definition 0 has an invalid skillLocations asset path at index 0",
        ),
        (
            "invalid-command.json",
            "agent definition 0 has an invalid command candidate at index 0",
        ),
    ] {
        let path = fixture(name);
        let source = fs::read_to_string(&path).expect("fixture readable");
        let output = run_validator(Some(&path));
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{name} should fail");
        assert!(output.stdout.is_empty());
        assert!(stderr.contains(expected), "{name}: {stderr}");
        assert!(
            !stderr.contains(&source),
            "{name} error must not echo the input body"
        );
    }
}

#[test]
fn validator_distinguishes_usage_and_unreadable_input() {
    let missing = run_validator(Some(&fixture("missing.json")));
    assert_eq!(missing.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&missing.stderr).trim(),
        "Definition catalog could not be read"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_validate-definitions"))
        .args(["one.json", "two.json"])
        .output()
        .expect("validator starts");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        "Usage: validate-definitions [catalog.json]"
    );
}

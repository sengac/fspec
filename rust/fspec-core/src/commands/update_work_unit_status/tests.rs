use std::fs;

use tempfile::TempDir;

use super::discard_transition;
use super::review::{ast_research_error_message, is_in_capture_mode};

// Feature: spec/features/update-work-unit-status-rust-port.feature
//
// Locks in the capture-mode AST-research error variant, mirroring
// `buildASTResearchErrorMessage()` in `src/utils/review-validation.ts`.

#[test]
fn ast_research_message_cli_variant_directs_to_astgrep_command() {
    // @step Given a work unit with an ast-research attachment requirement and FSPEC_CAPTURE_MODE is not set
    // @step When I dispatch update-work-unit-status for it with status "testing" without the required attachment
    let message = ast_research_error_message(false);

    // @step Then the error message says to run `fspec astgrep --help` first
    assert!(message
        .contains("Cannot transition to testing - no AST research performed during discovery."));
    assert!(message.contains("FIRST run: fspec astgrep --help"));
    // @step And the error message says to use `fspec astgrep --pattern <pattern> --lang <language> [--path <path>]`
    assert!(message
        .contains("THEN use: fspec astgrep --pattern <pattern> --lang <language> [--path <path>]"));
    // @step And the error message does not mention `fspec research --tool=ast`
    assert!(!message.contains("Use the AstGrep tool"));
    assert!(!message.contains("fspec research --tool=ast"));
}

#[test]
fn ast_research_message_capture_variant_directs_to_astgrep() {
    // @step Given a work unit with an ast-research attachment requirement and FSPEC_CAPTURE_MODE is set to "1"
    // @step When I dispatch update-work-unit-status for it with status "testing" without the required attachment
    let message = ast_research_error_message(true);

    // @step Then the error message says to use the AstGrep tool to analyze relevant code
    assert!(message
        .contains("Cannot transition to testing - no AST research performed during discovery."));
    assert!(message.contains("Use the AstGrep tool to analyze relevant code in the codebase."));
    // @step And the error message does not mention `fspec astgrep`
    assert!(!message.contains("fspec astgrep"));
}

// BUG-722 rule 3: the same-status no-append guard must not swallow a WT-018
// discard entry — discarding a session records the discard even when the
// restored status equals the card's current status.
#[test]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
fn discard_to_same_status_still_records_discard_entry() {
    let tmp = TempDir::new().expect("tempdir");
    let spec = tmp.path().join("spec");
    fs::create_dir_all(&spec).expect("mkdir spec");
    fs::write(
        spec.join("work-units.json"),
        r#"{
  "version": "0.7.1",
  "meta": { "version": "1.0.0", "lastUpdated": "2026-06-01T00:00:00.000Z" },
  "workUnits": {
    "AUTH-001": {
      "id": "AUTH-001", "title": "Login", "type": "story", "status": "done",
      "createdAt": "2026-06-01T00:00:00.000Z", "updatedAt": "2026-06-01T00:00:00.000Z",
      "stateHistory": [{ "state": "done", "timestamp": "2026-06-01T01:00:00.000Z" }]
    }
  },
  "states": { "backlog": [], "specifying": [], "testing": [], "implementing": [], "validating": [], "done": ["AUTH-001"], "blocked": [] }
}"#,
    )
    .expect("write work-units.json");

    let result = discard_transition(tmp.path(), "AUTH-001", "done", None, "session-1")
        .expect("discard to same status succeeds");

    assert!(
        result.contains("AUTH-001"),
        "rendered output names the unit: {result}"
    );
    let raw = fs::read_to_string(spec.join("work-units.json")).expect("read back");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    let history = data["workUnits"]["AUTH-001"]["stateHistory"]
        .as_array()
        .expect("stateHistory array");
    assert_eq!(
        history.len(),
        2,
        "discard appends exactly one entry: {history:?}"
    );
    let last = &history[1];
    assert_eq!(last["state"].as_str(), Some("done"));
    assert_eq!(last["reason"].as_str(), Some("discard"));
    assert_eq!(last["discardOf"].as_str(), Some("session-1"));
}

#[test]
fn capture_mode_defaults_to_false_for_cli() {
    // @step Given FSPEC_CAPTURE_MODE is not set to "1" (CLI default)
    // @step Then capture mode is false, matching the TS CLI default
    if std::env::var("FSPEC_CAPTURE_MODE")
        .map(|v| v == "1")
        .unwrap_or(false)
    {
        // Environment explicitly opts in; nothing to assert in that case.
        return;
    }
    assert!(!is_in_capture_mode());
}

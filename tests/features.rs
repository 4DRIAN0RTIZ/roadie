use std::path::PathBuf;

use roadie::features::{document, save};

const BODY: &str = "Why.\n- [ ] Move the `cursor`\n- [x] Insert\n";

const FILE: &str = r#"{
  "project": "demo",
  "rules": { "one_feature_at_a_time": true },
  "features": [
    { "id": 1, "issue": 2, "acceptance": ["Untouched."] },
    {
      "id": 4,
      "issue": 7,
      "steps": ["keep me"],
      "acceptance": ["Arrows move it.", "Tests pass."],
      "task_acceptance": { "Move the cursor": [1] },
      "status": "pending"
    }
  ]
}
"#;

fn dir(name: &str, file: Option<&str>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("roadie-feat-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    if let Some(text) = file {
        std::fs::write(dir.join("feature_list.json"), text).unwrap();
    }
    dir
}

fn read(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join("feature_list.json")).unwrap()
}

fn json(dir: &std::path::Path) -> serde_json::Value {
    serde_json::from_str(&read(dir)).unwrap()
}

#[test]
fn the_document_groups_criteria_by_task() {
    let d = dir("doc", Some(FILE));
    assert_eq!(
        document(&d, 7, BODY).unwrap(),
        "## Move the `cursor`\n- Arrows move it.\n\n## Insert\n\n## General\n- Tests pass.\n"
    );
}

#[test]
fn saving_rewrites_only_that_entry_and_recomputes_positions() {
    let d = dir("save", Some(FILE));
    let edited = "## Move the `cursor`\n- Home jumps to the start.\n- Arrows move it.\n\n## Insert\n- Arrows move it.\n\n## General\n- Tests pass.\n";
    save(&d, 7, BODY, "T", "pending", edited).unwrap();
    let entry = &json(&d)["features"][1];
    assert_eq!(
        entry["acceptance"],
        serde_json::json!(["Home jumps to the start.", "Arrows move it.", "Tests pass."])
    );
    assert_eq!(
        entry["task_acceptance"],
        serde_json::json!({"Move the `cursor`": [1, 2], "Insert": [2]})
    );
    assert_eq!(entry["steps"], serde_json::json!(["keep me"]));
    let (before, after) = (
        &FILE[..FILE.find("      \"acceptance\"").unwrap()],
        read(&d),
    );
    assert!(after.starts_with(before), "{after}");
    assert!(
        after.ends_with("      \"status\": \"pending\"\n    }\n  ]\n}\n"),
        "{after}"
    );
}

#[test]
fn an_untouched_document_writes_nothing() {
    let d = dir("same", Some(FILE));
    let doc = document(&d, 7, BODY).unwrap();
    save(&d, 7, BODY, "T", "pending", &doc).unwrap();
    assert_eq!(read(&d), FILE);
}

#[test]
fn removing_every_tied_criterion_drops_the_map() {
    let d = dir("drop", Some(FILE));
    save(&d, 7, BODY, "T", "pending", "## General\n- Only this.\n").unwrap();
    let entry = &json(&d)["features"][1];
    assert!(entry.get("task_acceptance").is_none());
    assert_eq!(entry["acceptance"], serde_json::json!(["Only this."]));
}

#[test]
fn an_issue_without_an_entry_gets_one() {
    let d = dir("new", Some(FILE));
    save(
        &d,
        9,
        BODY,
        "New \"one\"",
        "in_progress",
        "## Insert\n- Works.\n",
    )
    .unwrap();
    let entry = &json(&d)["features"][2];
    assert_eq!(entry["id"], 5);
    assert_eq!(entry["issue"], 9);
    assert_eq!(entry["title"], "New \"one\"");
    assert_eq!(entry["status"], "in_progress");
    assert_eq!(entry["task_acceptance"], serde_json::json!({"Insert": [1]}));
    assert!(read(&d).contains("{ \"id\": 1, \"issue\": 2, \"acceptance\": [\"Untouched.\"] }"));
}

#[test]
fn the_file_is_created_only_when_there_is_something_to_save() {
    let d = dir("create", None);
    let empty = document(&d, 7, BODY).unwrap();
    save(&d, 7, BODY, "T", "pending", &empty).unwrap();
    assert!(!d.join("feature_list.json").exists());
    save(&d, 7, BODY, "T", "pending", "- Works.\n").unwrap();
    assert_eq!(json(&d)["features"][0]["acceptance"][0], "Works.");
}

#[test]
fn broken_or_ambiguous_files_and_stray_lines_are_left_alone() {
    let twice = r#"{"features":[{"issue":7},{"issue":7}]}"#;
    for (name, file, edited) in [
        ("broken", "{ nope", "- x\n"),
        ("twice", twice, "- x\n"),
        ("stray", FILE, "no bullet\n"),
    ] {
        let d = dir(name, Some(file));
        assert!(save(&d, 7, BODY, "T", "pending", edited).is_err(), "{name}");
        assert_eq!(read(&d), file, "{name}");
    }
}

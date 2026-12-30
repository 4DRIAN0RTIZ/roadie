use std::path::PathBuf;

use roadie::features::{document, save, Target};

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

/// Saves over the document as it was `opened`.
fn store(d: &std::path::Path, number: u64, opened: &str, edited: &str) -> anyhow::Result<()> {
    let target = Target {
        number,
        body: BODY,
        title: "T",
        status: "pending",
    };
    save(d, &target, opened, edited)
}

/// Opens and saves in one go.
fn edit(d: &std::path::Path, number: u64, edited: &str) -> anyhow::Result<()> {
    store(d, number, &document(d, number, BODY)?, edited)
}

fn save_as(
    d: &std::path::Path,
    number: u64,
    title: &str,
    status: &str,
    edited: &str,
) -> anyhow::Result<()> {
    let target = Target {
        number,
        body: BODY,
        title,
        status,
    };
    save(d, &target, &document(d, number, BODY)?, edited)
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
    save_as(&d, 7, "T", "pending", edited).unwrap();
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
    save_as(&d, 7, "T", "pending", &doc).unwrap();
    assert_eq!(read(&d), FILE);
}

#[test]
fn removing_every_tied_criterion_drops_the_map() {
    let d = dir("drop", Some(FILE));
    save_as(&d, 7, "T", "pending", "## General\n- Only this.\n").unwrap();
    let entry = &json(&d)["features"][1];
    assert!(entry.get("task_acceptance").is_none());
    assert_eq!(entry["acceptance"], serde_json::json!(["Only this."]));
}

#[test]
fn an_issue_without_an_entry_gets_one() {
    let d = dir("new", Some(FILE));
    save_as(&d, 9, "New \"one\"", "in_progress", "## Insert\n- Works.\n").unwrap();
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
    save_as(&d, 7, "T", "pending", &empty).unwrap();
    assert!(!d.join("feature_list.json").exists());
    save_as(&d, 7, "T", "pending", "- Works.\n").unwrap();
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
        assert!(edit(&d, 7, edited).is_err(), "{name}");
        assert_eq!(read(&d), file, "{name}");
    }
}

#[test]
fn changes_made_while_editing_are_not_overwritten() {
    let d = dir("stale", Some(FILE));
    let opened = document(&d, 7, BODY).unwrap();
    let other = FILE.replace("Tests pass.", "Changed by an agent.");
    std::fs::write(d.join("feature_list.json"), &other).unwrap();
    for edited in [opened.clone(), format!("{opened}- Mine.\n")] {
        let result = store(&d, 7, &opened, &edited);
        assert_eq!(result.is_err(), edited != opened, "{edited}");
        assert_eq!(read(&d), other);
    }
}

#[test]
fn a_planted_link_is_never_written_through() {
    let d = dir("link", Some(FILE));
    let outside = dir("outside", None).join("victim");
    std::fs::write(&outside, "mine").unwrap();
    std::os::unix::fs::symlink(&outside, d.join("feature_list.json.roadie-tmp")).unwrap();
    edit(&d, 7, "- x\n").unwrap();
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "mine");
}

#[test]
fn criteria_that_are_not_text_are_not_thrown_away() {
    let file = r#"{"features":[{"issue":7,"acceptance":["a",{"b":1}]}]}"#;
    let d = dir("types", Some(file));
    assert!(document(&d, 7, BODY).is_err());
    assert!(edit(&d, 7, "- x\n").is_err());
    assert_eq!(read(&d), file);
}

#[test]
fn an_empty_checkbox_does_not_block_saving() {
    let d = dir("emptybox", Some(FILE));
    let body = "- [ ] \n- [ ] Insert\n";
    let opened = document(&d, 7, body).unwrap();
    assert!(!opened.contains("## \n"), "{opened}");
    let target = Target {
        number: 7,
        body,
        title: "T",
        status: "pending",
    };
    save(&d, &target, &opened, &format!("{opened}- y\n")).unwrap();
}

#[test]
fn entries_without_criteria_or_map_gain_them() {
    for (name, entry) in [
        ("bare", r#"{"issue":7}"#),
        ("nomap", r#"{"issue":7,"acceptance":[]}"#),
        (
            "mapfirst",
            r#"{"task_acceptance":{"Insert":[1]},"issue":7,"acceptance":["old"]}"#,
        ),
    ] {
        let d = dir(name, Some(&format!(r#"{{"features":[{entry}]}}"#)));
        edit(&d, 7, "## Insert\n- new\n").unwrap();
        let saved = &json(&d)["features"][0];
        assert_eq!(saved["acceptance"], serde_json::json!(["new"]), "{name}");
        assert_eq!(
            saved["task_acceptance"],
            serde_json::json!({"Insert": [1]}),
            "{name}"
        );
        edit(&d, 7, "- new\n").unwrap();
        assert!(
            json(&d)["features"][0].get("task_acceptance").is_none(),
            "{name}"
        );
    }
}

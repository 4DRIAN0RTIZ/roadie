//! `roadie tasks`, run through the binary against a stub `gh`.
mod common;

use std::path::Path;
use std::process::{Command, Output, Stdio};

use common::Sandbox;

const ISSUE: &str = r###"{"number":7,"title":"[roadmap] Text cursor","body":"Why.\r\n- [x] Move the `cursor`\r\n  - [ ] Insert at the cursor\r\nNot a task\r\n"}"###;

const FEATURES: &str = r#"{"features":[
  {"issue":7,"acceptance":["Arrows move it.","Typing inserts there.","Tests pass."],
   "task_acceptance":{"Move the cursor":[1]}},
  {"issue":8,"acceptance":["Another issue."]}
]}"#;

fn sandbox(name: &str) -> Sandbox {
    let sb = Sandbox::new(name);
    sb.git_repo("widgets", Some("git@github.com:acme/widgets.git"));
    sb.put("working.txt", "7\n");
    sb.put("view.json", ISSUE);
    sb
}

fn run_in(sb: &Sandbox, dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_roadie"))
        .arg("tasks")
        .args(args)
        .current_dir(dir)
        .env("ROADMAP_PROJECTS_DIR", &sb.projects)
        .env("ROADMAP_GH", sb.stubs.join("gh"))
        .env("COLUMNS", "60")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Output without ANSI color sequences.
fn plain(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut chars = std::str::from_utf8(bytes).unwrap().chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            chars.by_ref().find(|c| c.is_ascii_alphabetic());
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn shows_the_checklist_of_the_working_issue() {
    let sb = sandbox("tasks-working");
    let out = run_in(&sb, &sb.root, &["widgets"]);
    assert!(out.status.success(), "{}", plain(&out.stderr));
    assert_eq!(
        plain(&out.stdout),
        "#7 Text cursor\n1/2 done\n\n✔  Move the cursor\n\n☐  Insert at the cursor\n"
    );
    assert!(sb
        .gh_log()
        .iter()
        .any(|l| l.starts_with("issue\tlist\t--label\troadmap:working")));
}

#[test]
fn a_number_picks_the_issue_without_asking_for_the_working_one() {
    let sb = sandbox("tasks-number");
    assert!(run_in(&sb, &sb.root, &["widgets", "7"]).status.success());
    let log = sb.gh_log();
    assert!(log.iter().any(|l| l.starts_with("issue\tview\t7")));
    assert!(!log.iter().any(|l| l.starts_with("issue\tlist")));
}

#[test]
fn without_a_repo_it_uses_the_one_around_the_current_folder() {
    let sb = sandbox("tasks-cwd");
    let sub = sb.projects.join("widgets/src");
    std::fs::create_dir_all(&sub).unwrap();
    let out = run_in(&sb, &sub, &[]);
    assert!(plain(&out.stdout).starts_with("#7 Text cursor\n"));
}

#[test]
fn says_so_when_nothing_is_in_working() {
    let sb = sandbox("tasks-idle");
    sb.put("working.txt", "");
    let out = run_in(&sb, &sb.root, &["widgets"]);
    assert!(out.status.success());
    assert_eq!(plain(&out.stdout), "No issue in working\n");
}

#[test]
fn rejects_a_missing_repo_and_extra_arguments() {
    let sb = sandbox("tasks-bad");
    let out = run_in(&sb, &sb.root, &["nope"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(plain(&out.stderr).contains("is not a git repo"));
    for args in [&["widgets", "other"][..], &["1", "2"], &["--nope"]] {
        let out = run_in(&sb, &sb.root, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
    assert!(sb.gh_log().is_empty());
}

#[test]
fn criteria_show_under_their_task_and_the_rest_are_general() {
    let sb = sandbox("tasks-criteria");
    std::fs::write(sb.projects.join("widgets/feature_list.json"), FEATURES).unwrap();
    let issue: serde_json::Value = serde_json::from_str(ISSUE).unwrap();
    let text = roadie::tasks::render(
        &roadie::tasks::Checklist::new(
            7,
            issue["title"].as_str().unwrap(),
            issue["body"].as_str().unwrap(),
        ),
        60,
        1,
        Some(&roadie::tasks::Criteria::load(
            &sb.projects.join("widgets"),
            7,
        )),
    );
    let text = plain(text.as_bytes());
    assert!(text.contains(
        "✔  Move the cursor\n   • Arrows move it.\n   General criteria:\n   • Typing inserts there.\n   • Tests pass.\n"
    ), "{text}");
    assert!(!text.contains("Another issue."));
}

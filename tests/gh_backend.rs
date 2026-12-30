//! `GhBackend` against stub `gh` executable and real temp git
//! repos: exact argv, fixture parsing, error surfacing. Hermetic and offline.
mod common;

use common::{fixture, Sandbox};
use roadie::backend::{Backend, NewIssue};
use roadie::domain::{self, Column};

const ACME: &str = "git@github.com:acme/widgets.git";

fn sandbox_with_repo(name: &str) -> Sandbox {
    let sb = Sandbox::new(name);
    sb.git_repo("widgets", Some(ACME));
    sb
}

#[test]
fn repos_scan_finds_only_git_dirs_with_a_github_origin_sorted() {
    let sb = Sandbox::new("scan");
    sb.git_repo("zeta", Some("https://github.com/acme/zeta"));
    sb.git_repo("alpha", Some("ssh://git@github.com/acme/alpha.git"));
    sb.git_repo("gitlab", Some("git@gitlab.com:acme/gitlab.git"));
    sb.git_repo("noremote", None);
    sb.git_repo(".hidden", Some(ACME));
    std::fs::create_dir_all(sb.projects.join("plain-dir")).unwrap();
    std::fs::write(sb.projects.join("file.txt"), "x").unwrap();
    let repos = sb.backend().repos().unwrap();
    assert_eq!(repos, vec!["alpha", "zeta"]);
    assert!(sb.gh_log().is_empty(), "the scan must not call gh");
}

#[test]
fn repos_errors_when_projects_dir_is_missing() {
    let sb = Sandbox::new("nodir");
    std::fs::remove_dir_all(&sb.projects).unwrap();
    assert!(sb.backend().repos().is_err());
}

#[test]
fn slug_comes_from_the_origin_remote() {
    let sb = sandbox_with_repo("slug");
    assert_eq!(sb.backend().slug("widgets").unwrap(), "acme/widgets");
    sb.git_repo("other", Some("git@gitlab.com:a/b.git"));
    assert!(sb.backend().slug("other").is_err());
}

#[test]
fn list_issues_parses_fixture_and_asks_for_all_states_limit_300() {
    let sb = sandbox_with_repo("list");
    let issues = sb.backend().list_issues("widgets").unwrap();
    assert_eq!(issues.len(), 4);
    let by = |n: u64| issues.iter().find(|i| i.number == n).unwrap();
    assert_eq!(by(12).column(), Column::Working);
    assert_eq!(by(12).milestone_title(), Some("M1"));
    assert_eq!(by(12).assignees[0].login, "neandertech");
    assert_eq!(by(12).display_title(), "Card grid");
    assert_eq!(by(13).column(), Column::Planned);
    assert_eq!(by(13).milestone, None);
    assert_eq!(by(14).column(), Column::Idea);
    assert_eq!(by(15).column(), Column::Done);
    let log = sb.gh_log();
    assert_eq!(log.len(), 1);
    let call = &log[0];
    assert!(call.starts_with("issue\tlist\t"), "{call}");
    for part in [
        "--label\troadmap",
        "--state\tall",
        "--limit\t300",
        "--json\t",
    ] {
        assert!(call.contains(part), "missing {part} in {call}");
    }
}

#[test]
fn repo_summary_counts_open_issues_and_reads_the_description() {
    let sb = sandbox_with_repo("summary");
    let s = sb.backend().repo_summary("widgets").unwrap();
    assert_eq!(s.counts, [1, 1, 0, 1]); // idea, planned, now, working (open only)
    assert_eq!(s.active.as_deref(), Some("Card grid"));
    assert_eq!(s.description, "Kanban TUI over GitHub Issues");
    assert_eq!(s.latest_release.as_deref(), Some("v1.4.2"));
    let log = sb.gh_log();
    assert_eq!(
        log.len(),
        3,
        "one issues call, one description call and one release call"
    );
    for part in ["--state\topen", "--limit\t300", "number,title,labels"] {
        assert!(log[0].contains(part), "missing {part} in {}", log[0]);
    }
    assert!(log[1].starts_with("repo\tview\t"));
    assert!(log[1].contains("--json\tdescription"));
    assert!(
        log[2].starts_with("api\trepos/acme/widgets/releases/latest\t"),
        "{}",
        log[2]
    );
    assert!(log[2].contains("--jq\t.tag_name"));
}

#[test]
fn repo_without_releases_has_no_latest_release() {
    let sb = sandbox_with_repo("norelease");
    sb.put("release_err", "gh: Not Found (HTTP 404)");
    let s = sb.backend().repo_summary("widgets").unwrap();
    assert_eq!(s.latest_release, None);
}

#[test]
fn release_errors_other_than_404_are_surfaced() {
    let sb = sandbox_with_repo("releaseerr");
    sb.put("release_err", "gh: Server Error (HTTP 500)");
    let err = sb.backend().repo_summary("widgets").unwrap_err();
    assert!(err.to_string().contains("HTTP 500"), "{err}");
}

#[test]
fn null_description_becomes_empty() {
    let sb = sandbox_with_repo("nulldesc");
    sb.use_fixture("repo_view.txt", "repo_view_null.txt");
    assert_eq!(
        sb.backend().repo_summary("widgets").unwrap().description,
        ""
    );
}

#[test]
fn milestones_come_from_the_api_using_the_slug() {
    let sb = sandbox_with_repo("ms");
    assert_eq!(
        sb.backend().milestones("widgets").unwrap(),
        vec!["M1", "M2"]
    );
    let call = &sb.gh_log()[0];
    assert!(
        call.starts_with("api\trepos/acme/widgets/milestones\t"),
        "{call}"
    );
}

#[test]
fn gh_failure_surfaces_stderr_without_panicking() {
    let sb = sandbox_with_repo("fail");
    sb.fail_gh("HTTP 401: Bad credentials\n");
    let b = sb.backend();
    for err in [
        b.list_issues("widgets").unwrap_err(),
        b.repo_summary("widgets").map(|_| ()).unwrap_err(),
        b.milestones("widgets").map(|_| ()).unwrap_err(),
    ] {
        let msg = format!("{err:#}");
        assert!(msg.contains("Bad credentials"), "{msg}");
        assert!(msg.contains("gh"), "{msg}");
    }
}

#[test]
fn missing_program_and_silent_failure_are_readable() {
    let sb = sandbox_with_repo("missing");
    let b = roadie::backend::GhBackend::with_paths(sb.projects.clone(), sb.stubs.join("nope-gh"));
    let msg = format!("{:#}", b.list_issues("widgets").unwrap_err());
    assert!(msg.contains("failed to run"), "{msg}");
    sb.fail_gh(""); // exit 1 with empty stderr
    let msg = format!("{:#}", sb.backend().list_issues("widgets").unwrap_err());
    assert!(msg.contains("command failed"), "{msg}");
}

#[test]
fn malformed_json_is_an_error_not_a_panic() {
    let sb = sandbox_with_repo("badjson");
    sb.use_fixture("issue_list.json", "issue_list_malformed.json");
    assert!(sb.backend().list_issues("widgets").is_err());
    assert!(sb.backend().repo_summary("widgets").is_err());
}

#[test]
fn invalid_repo_names_are_rejected_before_any_command_runs() {
    let sb = sandbox_with_repo("names");
    let b = sb.backend();
    for bad in ["../etc", "/abs/path", ".hidden", "a/b", ""] {
        assert!(b.list_issues(bad).is_err(), "{bad:?}");
        assert!(b.slug(bad).is_err(), "{bad:?}");
        assert!(b.repo_summary(bad).is_err(), "{bad:?}");
    }
    assert!(sb.gh_log().is_empty());
}

#[test]
fn create_returns_the_url_and_passes_the_expected_args() {
    let sb = sandbox_with_repo("create");
    let out = sb
        .backend()
        .create(
            "widgets",
            &NewIssue {
                title: "[roadmap] Brand new".into(),
                body: "why".into(),
                status: Column::Planned,
                milestone: Some("M1".into()),
            },
        )
        .unwrap();
    assert_eq!(out, "https://github.com/acme/widgets/issues/42");
    assert_eq!(domain::issue_number_from_url(&out), Some(42));
    assert_eq!(
        sb.writes(),
        vec!["issue\tcreate\t--title\t[roadmap] Brand new\t--label\troadmap,roadmap:planned\t--body\twhy\t--milestone\tM1"]
    );
}

#[test]
fn edit_comment_and_reopen_call_gh_with_exact_args() {
    let sb = sandbox_with_repo("mut");
    let b = sb.backend();
    b.edit("widgets", 5, "[roadmap] T", "body text").unwrap();
    b.comment("widgets", 5, "hello world").unwrap();
    b.reopen("widgets", 5).unwrap();
    assert_eq!(
        sb.gh_log(),
        vec![
            "issue\tedit\t5\t--title\t[roadmap] T\t--body\tbody text",
            "issue\tcomment\t5\t--body\thello world",
            "issue\treopen\t5",
        ]
    );
}

#[test]
fn set_status_removes_only_the_other_status_labels_present() {
    let sb = sandbox_with_repo("status");
    sb.put(
        "view_labels.txt",
        "bug\nroadmap\nroadmap:idea\nroadmap:now\n",
    );
    let b = sb.backend();
    b.set_status("widgets", 5, Column::Now).unwrap();
    assert_eq!(
        sb.gh_log(),
        vec![
            "issue\tview\t5\t--json\tlabels\t--jq\t.labels[].name",
            "issue\tedit\t5\t--remove-label\troadmap:idea\t--add-label\troadmap:now",
        ]
    );
    assert!(b.set_status("widgets", 5, Column::Done).is_err());
    assert_eq!(sb.gh_log().len(), 2);
}

#[test]
fn close_drops_the_status_labels() {
    let sb = sandbox_with_repo("close");
    sb.put("view_labels.txt", "roadmap\nroadmap:working\n");
    let b = sb.backend();
    b.close("widgets", 5, Some("shipped")).unwrap();
    sb.put("view_labels.txt", "roadmap\n");
    b.close("widgets", 6, None).unwrap();
    assert_eq!(
        sb.writes(),
        vec![
            "issue\tclose\t5\t--comment\tshipped",
            "issue\tedit\t5\t--remove-label\troadmap:working",
            "issue\tclose\t6",
        ]
    );
}

#[test]
fn close_reports_that_the_issue_closed_when_labels_cannot_be_read() {
    let sb = sandbox_with_repo("closeview");
    sb.put("view_fail", "boom\n");
    let err = sb.backend().close("widgets", 5, None).unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("#5 closed") && msg.contains("boom"), "{msg}");
}

#[test]
fn mutation_failure_is_reported() {
    let sb = sandbox_with_repo("mutfail");
    sb.fail_gh("label not found\n");
    let err = sb
        .backend()
        .set_status("widgets", 1, Column::Now)
        .unwrap_err();
    assert!(format!("{err:#}").contains("label not found"));
}

#[test]
fn fixtures_parse_on_their_own() {
    assert_eq!(
        domain::parse_issues(&fixture("issue_list.json"))
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        domain::parse_issues(&fixture("issue_list_with_new.json"))
            .unwrap()
            .len(),
        5
    );
}

/// Without `.git`, `gh` would walk up and write to a parent repository.
#[test]
fn a_folder_without_git_is_refused_before_gh_runs() {
    let sb = sandbox_with_repo("nogit");
    std::fs::create_dir_all(sb.projects.join("plain")).unwrap();
    let b = sb.backend();
    for repo in ["plain", "missing"] {
        let msg = format!("{:#}", b.reopen(repo, 1).unwrap_err());
        assert!(msg.contains("not a git repo"), "{msg}");
    }
    assert!(sb.gh_log().is_empty());
}

fn labels_created(sb: &Sandbox) -> Vec<String> {
    sb.gh_log()
        .iter()
        .filter_map(|l| l.strip_prefix("label\tcreate\t").map(String::from))
        .collect()
}

fn new_issue() -> NewIssue {
    NewIssue {
        title: "[roadmap] First".into(),
        body: "why".into(),
        status: Column::Idea,
        milestone: None,
    }
}

#[test]
fn creating_in_a_repo_without_labels_creates_them_and_retries() {
    let sb = sandbox_with_repo("nolabels");
    sb.put("no_labels", "");
    let out = sb.backend().create("widgets", &new_issue()).unwrap();
    assert_eq!(out, "https://github.com/acme/widgets/issues/42");
    assert_eq!(
        labels_created(&sb),
        [
            "roadmap",
            "roadmap:working",
            "roadmap:planned",
            "roadmap:idea",
            "roadmap:now"
        ]
    );
}

#[test]
fn moving_creates_only_the_missing_labels() {
    let sb = sandbox_with_repo("somelabels");
    sb.put("no_labels", "");
    sb.put("labels.txt", "bug\nRoadmap\nroadmap:idea\n");
    sb.backend().set_status("widgets", 5, Column::Now).unwrap();
    assert_eq!(
        labels_created(&sb),
        ["roadmap:working", "roadmap:planned", "roadmap:now"]
    );
}

#[test]
fn a_failure_unrelated_to_labels_is_reported_without_retrying() {
    let sb = sandbox_with_repo("otherfail");
    sb.put("no_labels", "");
    sb.put(
        "labels.txt",
        "roadmap\nroadmap:working\nroadmap:planned\nroadmap:idea\nroadmap:now\n",
    );
    let err = sb.backend().create("widgets", &new_issue()).unwrap_err();
    assert!(format!("{err:#}").contains("not found"));
    let creates = sb
        .gh_log()
        .iter()
        .filter(|l| l.starts_with("issue\tcreate"))
        .count();
    assert_eq!(creates, 1);
    assert!(labels_created(&sb).is_empty());
}

#[test]
fn a_label_that_cannot_be_created_is_reported() {
    let sb = sandbox_with_repo("labelfail");
    sb.put("no_labels", "");
    sb.put("label_fail", "HTTP 403\n");
    let err = sb.backend().create("widgets", &new_issue()).unwrap_err();
    assert!(format!("{err:#}").contains("HTTP 403"));
}

/// Retrying a create that failed for another reason could file a duplicate.
#[test]
fn a_missing_label_the_write_does_not_use_does_not_retry_it() {
    let sb = sandbox_with_repo("unused");
    sb.put("no_labels", "");
    sb.put("labels.txt", "roadmap\nroadmap:idea\n");
    assert!(sb.backend().create("widgets", &new_issue()).is_err());
    let creates = sb
        .gh_log()
        .iter()
        .filter(|l| l.starts_with("issue\tcreate"))
        .count();
    assert_eq!(creates, 1);
    assert!(labels_created(&sb).is_empty());
}

#[test]
fn a_move_is_run_again_after_creating_its_label() {
    let sb = sandbox_with_repo("moveagain");
    sb.put("no_labels", "");
    sb.backend().set_status("widgets", 5, Column::Now).unwrap();
    let edits: Vec<String> = sb
        .gh_log()
        .into_iter()
        .filter(|l| l.starts_with("issue\tedit"))
        .collect();
    assert_eq!(edits, ["issue\tedit\t5\t--add-label\troadmap:now"; 2]);
}

//! Data layer. Everything goes through `gh`, run inside the repo folder.
//! State lives in `roadmap:<status>` labels; done is a closed issue.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{anyhow, bail, Context, Result};

use crate::domain::{self, Column, Issue, RepoSummary};
use crate::features::Target;

/// Payload for creating a roadmap issue. `title` is already normalized
/// (`[roadmap] ` prefix present).
#[derive(Debug, Clone, PartialEq)]
pub struct NewIssue {
    pub title: String,
    pub body: String,
    pub status: Column,
    pub milestone: Option<String>,
}

/// `Send + Sync` so summary workers can share one backend across threads.
pub trait Backend: Send + Sync {
    /// Folder names under the projects dir that have a GitHub remote.
    fn repos(&self) -> Result<Vec<String>>;
    /// `owner/repo` of the repo's `origin` remote.
    fn slug(&self, repo: &str) -> Result<String>;
    /// All roadmap issues (open and closed).
    fn list_issues(&self, repo: &str) -> Result<Vec<Issue>>;
    fn milestones(&self, repo: &str) -> Result<Vec<String>>;
    /// Description plus open-issue stats: one `gh` call for issues, one for the repo.
    fn repo_summary(&self, repo: &str) -> Result<RepoSummary>;
    fn create(&self, repo: &str, issue: &NewIssue) -> Result<String>;
    fn edit(&self, repo: &str, number: u64, title: &str, body: &str) -> Result<()>;
    /// Rotate the state label (`roadmap:<status>`); `status` must not be Done.
    fn set_status(&self, repo: &str, number: u64, status: Column) -> Result<()>;
    fn comment(&self, repo: &str, number: u64, text: &str) -> Result<()>;
    fn close(&self, repo: &str, number: u64, comment: Option<&str>) -> Result<()>;
    fn reopen(&self, repo: &str, number: u64) -> Result<()>;
    fn open_url(&self, url: &str) -> Result<()>;
    /// Acceptance criteria of an issue as an editable document (`features`).
    fn criteria(&self, repo: &str, number: u64, body: &str) -> Result<String>;
    fn save_criteria(
        &self,
        repo: &str,
        target: &Target,
        opened: &str,
        document: &str,
    ) -> Result<()>;
}

/// `gh` arguments that create `issue`.
fn create_args(issue: &NewIssue) -> Vec<String> {
    let mut labels = domain::LABEL.to_string();
    if let Some(st) = issue.status.status_arg() {
        labels = format!("{labels},{}", status_label(st));
    }
    let title = domain::normalize_title(&issue.title);
    let mut a: Vec<String> = [
        "issue",
        "create",
        "--title",
        &title,
        "--label",
        &labels,
        "--body",
        &issue.body,
    ]
    .map(String::from)
    .to_vec();
    if let Some(m) = &issue.milestone {
        a.push("--milestone".into());
        a.push(m.clone());
    }
    a
}

fn status_label(status: &str) -> String {
    format!("{}:{status}", domain::LABEL)
}

pub struct GhBackend {
    projects_dir: PathBuf,
    gh_bin: PathBuf,
}

impl GhBackend {
    pub fn from_env() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let projects_dir = std::env::var_os("ROADMAP_PROJECTS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("Projects"));
        let gh_bin = std::env::var_os("ROADMAP_GH")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("gh"));
        Self::with_paths(projects_dir, gh_bin)
    }

    /// Explicit program paths (tests point these at stub scripts, so no
    /// process-wide PATH mutation is needed).
    pub fn with_paths(projects_dir: PathBuf, gh_bin: PathBuf) -> Self {
        Self {
            projects_dir,
            gh_bin,
        }
    }

    fn dir(&self, repo: &str) -> Result<PathBuf> {
        if repo.is_empty() || repo.contains('/') || repo.starts_with('.') {
            bail!("invalid repo name: {repo}");
        }
        Ok(self.projects_dir.join(repo))
    }

    fn exec(&self, prog: &Path, args: &[String], dir: Option<&Path>) -> Result<String> {
        let mut cmd = Command::new(prog);
        cmd.args(args).stdin(Stdio::null());
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        let out = cmd
            .output()
            .with_context(|| format!("failed to run {}", prog.display()))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let msg = err.trim();
            let msg = if msg.is_empty() {
                "command failed"
            } else {
                msg
            };
            return Err(anyhow!(
                "{} {}: {}",
                prog.display(),
                args.first().map(String::as_str).unwrap_or(""),
                msg
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn gh(&self, repo: &str, args: &[&str]) -> Result<String> {
        self.gh_in(&self.dir(repo)?, args)
    }

    /// Folder of `repo` under the projects dir; without one, of the repository
    /// that contains `cwd`.
    pub fn repo_dir(&self, repo: Option<&str>, cwd: &Path) -> Result<PathBuf> {
        let dir = match repo {
            Some(repo) => self.dir(repo)?,
            None => cwd
                .ancestors()
                .find(|d| d.join(".git").exists())
                .unwrap_or(cwd)
                .to_path_buf(),
        };
        if !dir.join(".git").exists() {
            bail!("{} is not a git repo", dir.display());
        }
        Ok(dir)
    }

    /// Number, title and body of issue `number`, or of the one in `working`.
    /// `None` when no number is given and nothing is in `working`.
    pub fn task_issue(
        &self,
        dir: &Path,
        number: Option<u64>,
    ) -> Result<Option<(u64, String, String)>> {
        let number = match number {
            Some(n) => n.to_string(),
            None => self.gh_in(
                dir,
                &[
                    "issue",
                    "list",
                    "--label",
                    &status_label("working"),
                    "--state",
                    "open",
                    "--limit",
                    "1",
                    "--json",
                    "number",
                    "--jq",
                    ".[0].number",
                ],
            )?,
        };
        let number = number.trim();
        if number.is_empty() {
            return Ok(None);
        }
        let out = self.gh_in(
            dir,
            &["issue", "view", number, "--json", "number,title,body"],
        )?;
        let v: serde_json::Value = serde_json::from_str(&out).context("unreadable issue")?;
        let text = |key: &str| v[key].as_str().unwrap_or_default().to_string();
        let number = v["number"].as_u64().context("issue without a number")?;
        Ok(Some((number, text("title"), text("body"))))
    }

    fn gh_in(&self, dir: &Path, args: &[&str]) -> Result<String> {
        // Without `.git`, `gh` would walk up and act on a parent repository.
        if !dir.join(".git").exists() {
            bail!("{} is not a git repo", dir.display());
        }
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        self.exec(&self.gh_bin, &args, Some(dir))
    }

    /// Status labels the issue carries now. `gh` fails when asked to remove a
    /// label the repo does not have, so only present ones are removed.
    fn present_status_labels(&self, repo: &str, number: &str) -> Result<Vec<String>> {
        let out = self.gh(
            repo,
            &[
                "issue",
                "view",
                number,
                "--json",
                "labels",
                "--jq",
                ".labels[].name",
            ],
        )?;
        Ok(out
            .lines()
            .filter(|l| {
                domain::STATUS_LABELS
                    .iter()
                    .any(|st| *l == status_label(st))
            })
            .map(String::from)
            .collect())
    }

    /// Creates the roadmap labels the repo lacks, only when one of them is in
    /// `used`, and says whether it did. Existing labels are left as they are.
    fn create_missing_labels(&self, repo: &str, used: &[&str]) -> Result<bool> {
        let out = self.gh(
            repo,
            &[
                "label", "list", "--limit", "1000", "--json", "name", "--jq", ".[].name",
            ],
        )?;
        let missing: Vec<String> = std::iter::once(domain::LABEL.to_string())
            .chain(domain::STATUS_LABELS.iter().map(|st| status_label(st)))
            // GitHub label names are case-insensitive.
            .filter(|label| !out.lines().any(|l| l.eq_ignore_ascii_case(label)))
            .collect();
        if !missing.iter().any(|label| used.contains(&label.as_str())) {
            return Ok(false);
        }
        for label in &missing {
            self.gh(repo, &["label", "create", label])?;
        }
        Ok(true)
    }

    /// Runs a `gh` write that applies the `used` labels. When it fails and the
    /// repo lacks one of them, the write cannot have happened: creates the
    /// labels and runs it once more. Any other failure is never repeated.
    fn gh_with_labels(&self, repo: &str, args: &[&str], used: &[&str]) -> Result<String> {
        self.gh(repo, args)
            .or_else(|err| match self.create_missing_labels(repo, used) {
                Ok(true) => self.gh(repo, args),
                Ok(false) => Err(err),
                Err(label_err) => Err(label_err.context(err.to_string())),
            })
    }

    fn latest_release(&self, repo: &str) -> Result<Option<String>> {
        let slug = self.slug(repo)?;
        match self.gh(
            repo,
            &[
                "api",
                &format!("repos/{slug}/releases/latest"),
                "--jq",
                ".tag_name",
            ],
        ) {
            Ok(out) => {
                let tag = out.trim();
                Ok((!tag.is_empty()).then(|| tag.to_string()))
            }
            // No releases: GitHub answers 404, that's "None", not a failure.
            Err(e) if e.to_string().contains("HTTP 404") => Ok(None),
            Err(e) => Err(e),
        }
    }
}

fn s(v: &str) -> String {
    v.to_string()
}

impl Backend for GhBackend {
    fn repos(&self) -> Result<Vec<String>> {
        // Local scan (no network): `roadmap repos` runs `gh repo view` per folder
        // and takes ~15s. A GitHub-looking origin remote is enough here.
        let mut names: Vec<String> = std::fs::read_dir(&self.projects_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().join(".git").exists())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|name| self.slug(name).is_ok())
            .collect();
        names.sort();
        Ok(names)
    }

    fn slug(&self, repo: &str) -> Result<String> {
        let dir = self.dir(repo)?;
        let out = self.exec(
            Path::new("git"),
            &[s("remote"), s("get-url"), s("origin")],
            Some(&dir),
        )?;
        domain::parse_remote(&out).ok_or_else(|| anyhow!("origin of {repo} is not a GitHub remote"))
    }

    fn list_issues(&self, repo: &str) -> Result<Vec<Issue>> {
        let out = self.gh(
            repo,
            &[
                "issue",
                "list",
                "--label",
                "roadmap",
                "--state",
                "all",
                "--limit",
                "300",
                "--json",
                "number,title,body,labels,state,milestone,assignees,url,updatedAt",
            ],
        )?;
        domain::parse_issues(&out)
    }

    fn repo_summary(&self, repo: &str) -> Result<RepoSummary> {
        let out = self.gh(
            repo,
            &[
                "issue",
                "list",
                "--label",
                "roadmap",
                "--state",
                "open",
                "--limit",
                "300",
                "--json",
                "number,title,labels",
            ],
        )?;
        let issues = domain::parse_issues(&out)?;
        let desc = self.gh(
            repo,
            &[
                "repo",
                "view",
                "--json",
                "description",
                "--jq",
                ".description // \"\"",
            ],
        )?;
        let mut summary = RepoSummary::from_issues(&desc, &issues);
        summary.latest_release = self.latest_release(repo)?;
        Ok(summary)
    }

    fn milestones(&self, repo: &str) -> Result<Vec<String>> {
        let slug = self.slug(repo)?;
        let out = self.gh(
            repo,
            &[
                "api",
                &format!("repos/{slug}/milestones"),
                "--jq",
                ".[].title",
            ],
        )?;
        Ok(out
            .lines()
            .map(String::from)
            .filter(|l| !l.is_empty())
            .collect())
    }

    fn create(&self, repo: &str, issue: &NewIssue) -> Result<String> {
        let args = create_args(issue);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        // `create_args` puts the comma-separated labels after `--label`.
        let used: Vec<&str> = args
            .iter()
            .skip_while(|a| **a != "--label")
            .nth(1)
            .map(|l| l.split(',').collect())
            .unwrap_or_default();
        Ok(self.gh_with_labels(repo, &args, &used)?.trim().to_string())
    }

    fn edit(&self, repo: &str, number: u64, title: &str, body: &str) -> Result<()> {
        let n = number.to_string();
        self.gh(
            repo,
            &["issue", "edit", &n, "--title", title, "--body", body],
        )
        .map(drop)
    }

    fn set_status(&self, repo: &str, number: u64, status: Column) -> Result<()> {
        let st = status
            .status_arg()
            .ok_or_else(|| anyhow!("done is not a status label"))?;
        let (n, target) = (number.to_string(), status_label(st));
        let present = self.present_status_labels(repo, &n)?;
        let mut args = vec!["issue", "edit", &n];
        for label in present.iter().filter(|l| **l != target) {
            args.extend(["--remove-label", label]);
        }
        args.extend(["--add-label", &target]);
        self.gh_with_labels(repo, &args, &[&target]).map(drop)
    }

    fn comment(&self, repo: &str, number: u64, text: &str) -> Result<()> {
        self.gh(
            repo,
            &["issue", "comment", &number.to_string(), "--body", text],
        )
        .map(drop)
    }

    fn close(&self, repo: &str, number: u64, comment: Option<&str>) -> Result<()> {
        let n = number.to_string();
        let mut args = vec!["issue", "close", &n];
        if let Some(c) = comment {
            args.extend(["--comment", c]);
        }
        self.gh(repo, &args)?;
        let present = self
            .present_status_labels(repo, &n)
            .with_context(|| format!("#{n} closed, but its labels could not be read"))?;
        if present.is_empty() {
            return Ok(());
        }
        let mut args = vec!["issue", "edit", &n];
        for label in &present {
            args.extend(["--remove-label", label]);
        }
        self.gh(repo, &args).map(drop)
    }

    fn reopen(&self, repo: &str, number: u64) -> Result<()> {
        self.gh(repo, &["issue", "reopen", &number.to_string()])
            .map(drop)
    }

    fn criteria(&self, repo: &str, number: u64, body: &str) -> Result<String> {
        crate::features::document(&self.repo_dir(Some(repo), Path::new("."))?, number, body)
    }

    fn save_criteria(
        &self,
        repo: &str,
        target: &Target,
        opened: &str,
        document: &str,
    ) -> Result<()> {
        let dir = self.repo_dir(Some(repo), Path::new("."))?;
        crate::features::save(&dir, target, opened, document)
    }

    fn open_url(&self, url: &str) -> Result<()> {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        Command::new(opener)
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("failed to run {opener}"))?;
        Ok(())
    }
}

#[cfg(test)]
pub mod fake {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// In-memory backend recording every mutation as a string.
    #[derive(Default)]
    pub struct FakeBackend {
        pub repos: Vec<String>,
        pub issues: Mutex<Vec<Issue>>,
        pub summaries: HashMap<String, RepoSummary>,
        pub milestones: Vec<String>,
        pub calls: Mutex<Vec<String>>,
        pub fail_with: Mutex<Option<String>>,
        /// Every read (`list_issues`, `repo_summary`) as `"kind repo"`.
        pub reads: Mutex<Vec<String>>,
        /// Number of upcoming `list_issues` calls that do not yet include
        /// issues created through `create` (simulates GitHub list lag).
        pub list_lag: Mutex<u32>,
        pub pending: Mutex<Vec<Issue>>,
        pub criteria: Mutex<HashMap<u64, String>>,
    }

    impl FakeBackend {
        pub fn reads(&self) -> Vec<String> {
            self.reads.lock().unwrap().clone()
        }
        pub fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
        /// Applies a mutation to the stored issue so reloads see it.
        fn patch(&self, n: u64, f: impl FnOnce(&mut Issue)) {
            if let Some(i) = self
                .issues
                .lock()
                .unwrap()
                .iter_mut()
                .find(|i| i.number == n)
            {
                f(i);
            }
        }
        fn rec(&self, c: String) -> Result<()> {
            if let Some(e) = self.fail_with.lock().unwrap().clone() {
                bail!(e);
            }
            self.calls.lock().unwrap().push(c);
            Ok(())
        }
    }

    impl Backend for FakeBackend {
        fn repos(&self) -> Result<Vec<String>> {
            Ok(self.repos.clone())
        }
        fn slug(&self, repo: &str) -> Result<String> {
            Ok(format!("me/{repo}"))
        }
        fn list_issues(&self, repo: &str) -> Result<Vec<Issue>> {
            self.reads.lock().unwrap().push(format!("issues {repo}"));
            if let Some(e) = self.fail_with.lock().unwrap().clone() {
                bail!(e);
            }
            let mut lag = self.list_lag.lock().unwrap();
            let mut issues = self.issues.lock().unwrap();
            if *lag > 0 {
                *lag -= 1;
            } else {
                issues.append(&mut self.pending.lock().unwrap());
            }
            Ok(issues.clone())
        }
        fn milestones(&self, _repo: &str) -> Result<Vec<String>> {
            Ok(self.milestones.clone())
        }
        fn repo_summary(&self, repo: &str) -> Result<RepoSummary> {
            self.reads.lock().unwrap().push(format!("summary {repo}"));
            if let Some(e) = self.fail_with.lock().unwrap().clone() {
                bail!(e);
            }
            self.summaries
                .get(repo)
                .cloned()
                .ok_or_else(|| anyhow!("no summary for {repo}"))
        }
        fn create(&self, repo: &str, i: &NewIssue) -> Result<String> {
            self.rec(format!(
                "create {repo} {:?} {:?} {:?} {:?}",
                i.title, i.body, i.status, i.milestone
            ))?;
            let n = {
                let all = self.issues.lock().unwrap();
                let pend = self.pending.lock().unwrap();
                all.iter()
                    .chain(pend.iter())
                    .map(|i| i.number)
                    .max()
                    .unwrap_or(0)
                    + 1
            };
            let mut labels = vec![domain::Label {
                name: "roadmap".into(),
            }];
            if let Some(st) = i.status.status_arg() {
                labels.push(domain::Label {
                    name: format!("roadmap:{st}"),
                });
            }
            let made = Issue {
                number: n,
                title: i.title.clone(),
                body: i.body.clone(),
                state: "OPEN".into(),
                labels,
                milestone: i.milestone.clone().map(|title| domain::Milestone { title }),
                url: format!("https://github.com/me/{repo}/issues/{n}"),
                ..Default::default()
            };
            self.pending.lock().unwrap().push(made);
            if *self.list_lag.lock().unwrap() == 0 {
                self.issues
                    .lock()
                    .unwrap()
                    .append(&mut self.pending.lock().unwrap());
            }
            Ok(format!("https://github.com/me/{repo}/issues/{n}"))
        }
        fn edit(&self, repo: &str, n: u64, title: &str, body: &str) -> Result<()> {
            self.rec(format!("edit {repo} {n} {title:?} {body:?}"))?;
            self.patch(n, |i| {
                i.title = title.to_string();
                i.body = body.to_string();
            });
            Ok(())
        }
        fn set_status(&self, repo: &str, n: u64, st: Column) -> Result<()> {
            self.rec(format!("status {repo} {n} {}", st.title()))?;
            self.patch(n, |i| {
                i.labels.retain(|l| !l.name.starts_with("roadmap:"));
                i.labels.push(domain::Label {
                    name: format!("roadmap:{}", st.title()),
                });
                i.state = "OPEN".into();
            });
            Ok(())
        }
        fn comment(&self, repo: &str, n: u64, t: &str) -> Result<()> {
            self.rec(format!("comment {repo} {n} {t:?}"))
        }
        fn close(&self, repo: &str, n: u64, c: Option<&str>) -> Result<()> {
            self.rec(format!("close {repo} {n} {c:?}"))?;
            self.patch(n, |i| i.state = "CLOSED".into());
            Ok(())
        }
        fn reopen(&self, repo: &str, n: u64) -> Result<()> {
            self.rec(format!("reopen {repo} {n}"))?;
            self.patch(n, |i| i.state = "OPEN".into());
            Ok(())
        }
        fn open_url(&self, url: &str) -> Result<()> {
            self.rec(format!("open {url}"))
        }
        fn criteria(&self, _repo: &str, number: u64, _body: &str) -> Result<String> {
            let stored = self.criteria.lock().unwrap().get(&number).cloned();
            Ok(stored.unwrap_or_else(|| "## General\n".into()))
        }
        fn save_criteria(
            &self,
            repo: &str,
            target: &Target,
            _opened: &str,
            document: &str,
        ) -> Result<()> {
            let &Target {
                number,
                title,
                status,
                ..
            } = target;
            self.rec(format!(
                "criteria {repo} {number} {title} {status} {document:?}"
            ))?;
            self.criteria
                .lock()
                .unwrap()
                .insert(number, document.into());
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_args_prefix_the_title_once_and_map_options() {
        let n = NewIssue {
            title: "[roadmap] Foo".into(),
            body: "b".into(),
            status: Column::Planned,
            milestone: Some("M1".into()),
        };
        assert_eq!(
            create_args(&n),
            vec![
                "issue",
                "create",
                "--title",
                "[roadmap] Foo",
                "--label",
                "roadmap,roadmap:planned",
                "--body",
                "b",
                "--milestone",
                "M1"
            ]
        );
    }

    #[test]
    fn dir_rejects_traversal() {
        let b = GhBackend {
            projects_dir: "/x".into(),
            gh_bin: "gh".into(),
        };
        assert!(b.dir("../etc").is_err());
        assert!(b.dir("a/b").is_err());
        assert_eq!(b.dir("hteam-cli").unwrap(), PathBuf::from("/x/hteam-cli"));
    }
}

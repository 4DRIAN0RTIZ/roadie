# Contributing

## Development

```sh
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
```

Logic is behind a `Backend` trait (`src/backend.rs`); tests use a fake.

### Tests

The suite is hermetic (no network, no real `gh`, no real `HOME` or
cache) and runs in about a second.

- Unit tests live next to the code. `src/tui/flows.rs` holds end-to-end flow
  tests: scripted keys go through the real event handler, background loader
  and renderer (ratatui `TestBackend`) over `FakeBackend`, and assert on the
  rendered screen text. Time is injected (`Flow::advance`); animations are off
  unless a test enables them. The fake applies mutations to its issue list and
  can simulate GitHub list lag (`list_lag`).
- `tests/gh_backend.rs` and `tests/create_flow.rs` run the real `GhBackend`
  against stub executables. `tests/common/mod.rs` creates a temp sandbox with
  a shell-script stub for `gh` (passed via
  `GhBackend::with_paths`, so PATH is never mutated) and real `git init` repos
  with GitHub-looking origins. Every stub call is appended to a log
  (`sandbox.gh_log()` / `writes()`, args tab-separated) so tests assert
  the exact commands.
- Add a fixture: drop the canned output in `tests/fixtures/` and load it with
  `sandbox.use_fixture("<stub file>", "<fixture>")`. Stub files: `issue_list.json`
  (`gh issue list`; `issue_list.<n>.json` overrides the n-th call to simulate
  lag), `repo_view.txt` (description), `milestones.txt`, `issue_create.txt`, `view_labels.txt`.
  `sandbox.fail_gh("stderr")` makes every `gh` call exit 1.
- Env overrides for manual runs: `ROADMAP_GH`,
  `ROADMAP_PROJECTS_DIR`, `ROADMAP_CACHE_DIR`.

## Releases

Releases are automated with [git-cliff](https://git-cliff.org) and GitHub Actions.

- Branch model: work lands on `dev`, releases are cut from `main`.
- Push to `dev`: `changelog.yml` regenerates the `[Unreleased]` section of `CHANGELOG.md`.
- Push to `main`: `release.yml` computes the next version, bumps `Cargo.toml`/`Cargo.lock`, regenerates `CHANGELOG.md`, commits `chore(release): vX.Y.Z`, creates an annotated tag, publishes a GitHub Release (notes from git-cliff, `roadie-linux-x86_64` binary plus `.sha256`), and fast-forwards `dev` to `main`.
- Conventional commits drive the bump: `feat` bumps minor, `fix` (and other releasable types) bump patch, `type!:` or a `BREAKING CHANGE` footer bumps major (while below 1.0 git-cliff follows its configured 0.x rules). `chore`, `test`, `ci`, `style` and `build` do not appear in the changelog.
- Cut a release: merge `dev` into `main` and push (or run the "Publish release" workflow manually). If there is nothing new since the latest tag, no release is made.
- The same run publishes the crate to crates.io with trusted publishing. The crate needs a trusted publisher on crates.io for `4DRIAN0RTIZ/roadie` with the workflow `release.yml`.
- Requirements: a GitHub remote with both `dev` and `main` branches must exist, and Actions needs write access to contents (Settings > Actions > Workflow permissions).

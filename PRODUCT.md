# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Developers who keep several GitHub repositories on their machine, plan work as GitHub Issues, and prefer to stay in the terminal and on the keyboard. (Inferred from the repository.)

## Product Purpose

Roadie is a terminal-first Kanban board over GitHub Issues, built on the `roadmap` CLI. The project page (`docs/index.html`) succeeds when a visitor understands the tool within seconds, sees the TUI at work, and installs it. (Confirmed by the owner.)

## Positioning

Every local repository's roadmap issues in one keyboard-driven view, with no GitHub Projects v2: labels and issue state are the only data model.

## Operating Context

Runs beside the shell. Requires `git`, an authenticated `gh`, and the `roadmap` script.

## Capabilities and Constraints

- Columns: `idea | planned | now | working | done` (done = closed issue). WIP limit 1 for `working` per repo; a second one asks for confirmation.
- Repo picker card grid with an all-repos overview; lazy background loading; disk cache.
- Keys, cache, environment variables and command mapping are documented in `README.md`, the source of truth.
- Install: `cargo install roadie` from crates.io (publishing pending); releases also publish a `roadie-linux-x86_64` binary with a `.sha256`.
- The page is static HTML/CSS/JS in `docs/`, and reads version and last-update date from `docs/changelog.json`.

## Brand Commitments

Name: Roadie (wordmark written `roadie`). License: MIT. Repository: https://github.com/4DRIAN0RTIZ/roadie

## Evidence on Hand

`README.md`, `CHANGELOG.md`, `docs/changelog.json`, and the TUI source in `src/`. No testimonials, usage numbers, or screenshots; do not fabricate any.

## Product Principles

- GitHub stays the source of truth.
- The keyboard is the primary interface.
- Show cached data immediately and fetch behind.
- One active item per repository is a deliberate constraint.

## Page Emphasis

The owner wants the page to stress the methodology of staying in control of work: a fixed five-state flow, one `working` item per repository, and every move recorded in GitHub. (Confirmed by the owner.)

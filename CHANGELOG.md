# Changelog

All notable changes to roadie are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Bug Fixes
- *(tui)* Never overwrite criteria changed elsewhere or write through links
- *(docs)* Make the harness sample fail when it cannot verify


### Documentation
- Add a generic harness sample


### Features
- *(tui)* Show Roadie version in footer
- *(cli)* Add --help and --version
- *(cli)* Add roadie tasks for the working issue checklist
- *(tui)* Show and edit acceptance criteria from the issue detail

## [0.4.0] - 2026-12-30

### Bug Fixes
- *(backend)* Retry only when a label the write uses was missing


### Documentation
- *(site)* Redesign the landing page around the control method
- *(site)* Show gh commands and how to adopt the workflow
- Describe the roadmap workflow and acceptance criteria
- Install from crates.io and add package metadata
- Shorten the README and move reference material to the site


### Features
- *(backend)* Call gh directly instead of the roadmap script
- *(backend)* Create missing roadmap labels on first use

## [0.3.0] - 2026-10-18

### Bug Fixes
- *(forms)* Satisfy clippy for textarea editor
- *(forms)* Match roadmap issue template
- *(forms)* Route horizontal arrows to text cursor


### Features
- *(forms)* Enable cursor editing
- *(forms)* Enable cursor editing
- *(forms)* Prefill issue body
- *(forms)* Render editor cursor

## [0.2.1] - 2026-09-28

### Bug Fixes
- *(tui)* Resolve clippy unnecessary_cast and manual_div_ceil

## [0.2.0] - 2026-09-28

### Features
- *(tui)* Refresh a single repo card with u
- Add release metadata and project documentation site

## [0.1.0] - 2026-09-19

### Features
- First commit



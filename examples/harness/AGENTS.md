# AGENTS.md

A map for coding agents. Read only what you need, when you need it.

## Project

_What this repository is, how it is laid out and how to run it._

## Before starting

1. Run `./init.sh`. If it fails, fix the environment first.
2. Read `progress/current.md`.
3. Take **one** issue: the one already in `working`, otherwise the next one in
   `now`, then `planned`. Ask before taking an `idea`.
4. Move it to `working` in `roadie` (`m`, or `H`/`L`) and set its entry in
   `feature_list.json` to `in_progress`.
5. Follow along with `roadie tasks --watch`.

## Rules

- One issue in `working` at a time.
- Build only what the issue and its criteria ask for.
- Every change in behavior comes with a test.
- No new dependencies or secrets in the code without agreeing first.
- Ask before creating issues, labels or milestones.

## Closing

1. `./init.sh` passes and every acceptance criterion holds.
2. Tick the issue's checklist and close it, saying what you verified.
3. Set the entry to `done` and empty `progress/current.md`.

## New issues

Title `[roadmap] <what it does>`. A short description, then a `- [ ]`
checklist. Add its entry to `feature_list.json` at the same time.

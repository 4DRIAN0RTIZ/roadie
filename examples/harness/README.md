# Harness sample

A minimal setup so that you, or a coding agent, work the way
[WORKFLOW.md](../../WORKFLOW.md) describes: one issue at a time, with written
acceptance criteria.

```sh
cp -rn examples/harness/. /path/to/your/repo/
```

`-n` keeps the files you already have. Then:

1. Fill in the project section of `AGENTS.md`.
2. Set `TEST_CMD` in `init.sh`; until then it fails on purpose.
3. Replace the example entry in `feature_list.json`.
4. Remove this `README.md` if the copy brought it along.

You need `git`, an authenticated `gh`, `python3` and `roadie`.

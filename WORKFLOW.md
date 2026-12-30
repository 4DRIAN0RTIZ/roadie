# Workflow

How work is planned and closed with Roadie. It works in any GitHub repository
and needs no server: labels hold the state, a JSON file holds the criteria.

Want files to start from? Copy the [harness sample](examples/harness/).

## 1. States

| State | Label | Meaning |
| --- | --- | --- |
| idea | `roadmap` + `roadmap:idea` (or no status label) | Not confirmed yet. Write it down. |
| planned | `roadmap` + `roadmap:planned` | It will happen. |
| now | `roadmap` + `roadmap:now` | Next to be picked. |
| working | `roadmap` + `roadmap:working` | Being done. One per repository. |
| done | closed issue | Finished. |

Keep one status label at a time: moving an issue removes the old one and adds
the new one. Roadie does this for you (`H`/`L`).

Titles start with `[roadmap] `. Use a GitHub milestone only for a real phase
with several issues, not for a version number.

## 2. Set up a repository

With Roadie there is nothing to set up: it creates the missing labels the first
time you create or move an issue. To work without it, create them yourself:

```sh
gh label create roadmap --force
gh label create roadmap:idea --force
gh label create roadmap:planned --force
gh label create roadmap:now --force
gh label create roadmap:working --force
```

Then run `roadie`. Repositories under `~/Projects` with a GitHub `origin` show up.

## 3. Write an issue

A short summary (what and why) and, if it helps, a task checklist:

```md
Make the form text editable at any position.

- [ ] Move the cursor
- [ ] Insert at the cursor
```

## 4. Acceptance criteria

Keep a `feature_list.json` at the repository root. Each feature points to its
issue and lists what must be true before closing it.

```json
{
  "rules": { "one_feature_at_a_time": true },
  "features": [
    {
      "id": 1,
      "name": "issue_text_cursor",
      "title": "Text cursor in the form",
      "issue": 2,
      "status": "in_progress",
      "acceptance": [
        "Left and right arrows move the cursor.",
        "Typing inserts at the cursor, not at the end."
      ]
    }
  ]
}
```

`status` is one of `pending`, `in_progress`, `done` or `blocked`.

Write criteria as observable results, one per line. In the board, `Enter` shows
them under the issue and `a` edits them. `roadie tasks --watch`
shows the checklist of the issue in `working`; press Enter on a task to see its
criteria. By default they are general to the issue. To tie some to a task, add
`task_acceptance`, which maps the task text to positions in `acceptance`
(starting at 1):

```json
"task_acceptance": { "Move the cursor": [1] }
```

## 5. The loop

1. Capture the issue as `idea`, move it to `planned` once confirmed.
2. Add its entry to `feature_list.json` with the acceptance criteria.
3. Move it to `now`, then `working`. Keep only one in `working`.
4. Build until every criterion holds.
5. Set the feature to `done` and close the issue with a short comment.

# roadie

A keyboard Kanban in your terminal over the GitHub Issues of all your local
repositories. Five states (`idea`, `planned`, `now`, `working`, `done`), one
issue in `working` per repo, and no GitHub Projects v2.

Guide, keys and demo: **<https://roadie.cuevaneander.tech>**

## Install

Needs `git`, Rust with `cargo`, and an authenticated `gh`. Releases also ship a
[Linux binary](https://github.com/4DRIAN0RTIZ/roadie/releases/latest).

```sh
cargo install roadie
roadie
```

From a clone: `cargo install --path .`.

Roadie scans `~/Projects` (override with `ROADMAP_PROJECTS_DIR`) for
repositories with a GitHub `origin`. Press `?` for every key. `roadie --help` lists the options.

The issue detail shows its acceptance criteria and `a` edits them.
`roadie tasks --watch` follows the checklist of the issue in `working` next to
your editor.

## More

- [WORKFLOW.md](WORKFLOW.md): states, labels and acceptance criteria.
- [Harness sample](examples/harness/): files to copy into your own repository.
- [CONTRIBUTING.md](CONTRIBUTING.md): development, tests and releases.

## License

[MIT](LICENSE).

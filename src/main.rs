use roadie::{backend, tasks, tui};

const HELP: &str = "\
Keyboard Kanban over the GitHub Issues of your local repositories.

Usage: roadie [OPTIONS]
       roadie tasks [REPO] [ISSUE] [-w|--watch]

Commands:
  tasks  Checklist of the issue in working. REPO is a folder in the projects
         dir (default: the current repository). With --watch it refreshes;
         j/k or 1-9 focus a task, Enter shows its criteria from
         feature_list.json, 0 or Esc clear the focus, q quits.

Options:
  -h, --help     Print help
  -V, --version  Print version

Environment:
  ROADMAP_PROJECTS_DIR  Folder to scan for repositories [default: ~/Projects]

Press ? inside Roadie for every key.";

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    if let Some(arg) = args.next() {
        match arg.to_str() {
            Some("tasks") => {
                let rest = args.map(|a| a.to_string_lossy().into_owned());
                let options = match tasks::Options::parse(rest) {
                    Ok(options) => options,
                    Err(arg) => usage_error(&arg),
                };
                return tasks::run(&backend::GhBackend::from_env(), &options);
            }
            Some("-h" | "--help") => println!("{HELP}"),
            Some("-V" | "--version") => println!("roadie {}", env!("CARGO_PKG_VERSION")),
            _ => usage_error(&arg.to_string_lossy()),
        }
        return Ok(());
    }
    let backend = std::sync::Arc::new(backend::GhBackend::from_env());
    tui::run(backend)
}

fn usage_error(arg: &str) -> ! {
    eprintln!("error: unexpected argument '{arg}'\nTry 'roadie --help'.");
    std::process::exit(2);
}

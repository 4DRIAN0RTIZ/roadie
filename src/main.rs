use roadie::{backend, tui};

const HELP: &str = "\
Keyboard Kanban over the GitHub Issues of your local repositories.

Usage: roadie [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version

Environment:
  ROADMAP_PROJECTS_DIR  Folder to scan for repositories [default: ~/Projects]

Press ? inside Roadie for every key.";

fn main() -> anyhow::Result<()> {
    if let Some(arg) = std::env::args_os().nth(1) {
        match arg.to_str() {
            Some("-h" | "--help") => println!("{HELP}"),
            Some("-V" | "--version") => println!("roadie {}", env!("CARGO_PKG_VERSION")),
            _ => {
                eprintln!(
                    "error: unexpected argument '{}'\nTry 'roadie --help'.",
                    arg.to_string_lossy()
                );
                std::process::exit(2);
            }
        }
        return Ok(());
    }
    let backend = std::sync::Arc::new(backend::GhBackend::from_env());
    tui::run(backend)
}

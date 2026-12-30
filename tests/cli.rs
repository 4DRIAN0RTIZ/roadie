use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_roadie"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn version_flags_print_the_crate_version() {
    for flag in ["-V", "--version"] {
        let out = run(&[flag]);
        assert!(out.status.success(), "{flag}");
        assert_eq!(
            text(&out.stdout),
            format!("roadie {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn help_flags_print_usage() {
    for flag in ["-h", "--help"] {
        let out = run(&[flag]);
        assert!(out.status.success(), "{flag}");
        let help = text(&out.stdout);
        for part in ["Usage: roadie", "--version", "ROADMAP_PROJECTS_DIR"] {
            assert!(help.contains(part), "{flag} lacks {part}");
        }
    }
}

#[test]
fn unknown_arguments_fail_without_opening_the_tui() {
    let out = run(&["--nope"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(text(&out.stderr).contains("unexpected argument '--nope'"));
}

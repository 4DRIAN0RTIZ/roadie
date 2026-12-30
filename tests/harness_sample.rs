//! The sample `init.sh` must never pass without having checked anything.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

/// Exit status of the sample with this `TEST_CMD` and a stub `gh`.
fn init(name: &str, test_cmd: &str, gh: &str) -> bool {
    let dir = std::env::temp_dir().join(format!("roadie-sample-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/harness");
    fs::copy(
        format!("{sample}/feature_list.json"),
        dir.join("feature_list.json"),
    )
    .unwrap();
    let script = fs::read_to_string(format!("{sample}/init.sh")).unwrap();
    let script = script.replace("TEST_CMD=\"\"", &format!("TEST_CMD=\"{test_cmd}\""));
    fs::write(dir.join("init.sh"), script).unwrap();
    fs::write(dir.join("gh"), format!("#!/bin/sh\n{gh}\n")).unwrap();
    fs::set_permissions(dir.join("gh"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
    let status = Command::new("bash")
        .arg(dir.join("init.sh"))
        .env("PATH", path)
        .output()
        .unwrap()
        .status;
    let _ = fs::remove_dir_all(&dir);
    status.success()
}

#[test]
fn passes_only_when_backlog_and_tests_were_checked() {
    assert!(init("ok", "true", "echo 1"));
    assert!(!init("nocmd", "", "echo 1"));
    assert!(!init("nogh", "true", "exit 1"));
    assert!(!init("wip", "true", "echo 2"));
    assert!(!init("red", "false", "echo 0"));
}

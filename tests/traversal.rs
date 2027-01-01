#![cfg(unix)]

mod common;

use common::{dot_with_dirs, source_and_target, symlinks_supported};
use std::fs;

fn deny_listing(dir: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(dir, fs::Permissions::from_mode(0o300)).unwrap();
    if fs::read_dir(dir).is_ok() {
        eprintln!("skipping: this user can list directories without permission");
        return false;
    }
    true
}

#[test]
fn reports_source_errors_and_continues_to_later_files() {
    let (source, target) = source_and_target();
    let blocked = source.path().join("blocked");
    fs::create_dir(&blocked).unwrap();
    fs::write(source.path().join("visible"), "settings").unwrap();
    if !deny_listing(&blocked) {
        return;
    }

    for args in [&["list"][..], &["--dry-run", "link"][..]] {
        let output = dot_with_dirs(&source, &target).args(args).output().unwrap();
        let log = String::from_utf8_lossy(&output.stdout);
        assert!(!output.status.success(), "{args:?}: {log}");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(errors.contains("blocked"), "{errors}");
        assert!(!log.contains("blocked"), "{log}");
        assert!(log.contains("visible"), "{log}");
    }
}

#[test]
fn reports_backup_errors_and_continues_to_other_directories() {
    let (source, target) = source_and_target();
    fs::create_dir(source.path().join("blocked")).unwrap();
    fs::write(source.path().join("blocked/settings"), "").unwrap();
    fs::write(source.path().join("visible"), "").unwrap();
    let backup = target.path().join("visible.bak.2025-01-02_03-04-05");
    fs::write(&backup, "old").unwrap();
    let blocked = target.path().join("blocked");
    fs::create_dir(&blocked).unwrap();
    if !deny_listing(&blocked) {
        return;
    }

    for command in ["list", "remove"] {
        let output = dot_with_dirs(&source, &target)
            .args(["backup", command])
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stdout);
        assert!(!output.status.success(), "{command}: {log}");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(errors.contains("blocked"), "{errors}");
        assert!(!log.contains("blocked"), "{log}");
        if command == "list" {
            assert!(log.contains("visible.bak."), "{log}");
        }
    }
    assert!(!backup.exists());
}

#[test]
fn check_fails_when_a_linked_source_directory_becomes_unreadable() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    let blocked = source.path().join("blocked");
    fs::create_dir(&blocked).unwrap();
    fs::write(blocked.join("settings"), "settings").unwrap();
    assert!(
        dot_with_dirs(&source, &target)
            .arg("link")
            .status()
            .unwrap()
            .success()
    );
    if !deny_listing(&blocked) {
        return;
    }
    let output = dot_with_dirs(&source, &target)
        .arg("check")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("blocked"));
}

#[test]
fn lists_nested_executable_files_but_skips_pipes_and_sockets() {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;

    let (source, target) = source_and_target();
    let nested = source.path().join("nested");
    fs::create_dir(&nested).unwrap();
    let file = nested.join(".profile");
    fs::write(&file, "settings").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    let _socket = match UnixListener::bind(source.path().join("socket")) {
        Ok(socket) => Some(socket),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            eprintln!("skipping socket coverage: {error}");
            None
        }
        Err(error) => panic!("cannot create test socket: {error}"),
    };
    assert!(
        std::process::Command::new("mkfifo")
            .arg(source.path().join("pipe"))
            .status()
            .unwrap()
            .success()
    );

    let output = dot_with_dirs(&source, &target)
        .arg("list")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        file.canonicalize().unwrap().to_str().unwrap()
    );
}

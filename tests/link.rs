mod common;

use common::{dot_with_dirs, source_and_target, symlinks_supported};
use std::fs;

#[test]
fn creates_symlink_pointing_at_source_file() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();

    let status = dot_with_dirs(&source, &target)
        .arg("link")
        .status()
        .expect("failed to run dot");
    assert!(status.success());

    let linked = target.path().join("bashrc");
    let resolved = fs::canonicalize(&linked).expect("linked file should resolve");
    let expected = fs::canonicalize(source.path().join("bashrc")).unwrap();
    assert_eq!(resolved, expected);
}

#[test]
fn creates_nested_directories_and_links_nested_files() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::create_dir_all(source.path().join("config/app")).unwrap();
    fs::write(source.path().join("config/app/settings.toml"), "key = 1").unwrap();

    let status = dot_with_dirs(&source, &target)
        .arg("link")
        .status()
        .expect("failed to run dot");
    assert!(status.success());

    let linked = target.path().join("config/app/settings.toml");
    let resolved = fs::canonicalize(&linked).expect("linked file should resolve");
    let expected = fs::canonicalize(source.path().join("config/app/settings.toml")).unwrap();
    assert_eq!(resolved, expected);
}

#[test]
fn backs_up_existing_file_before_linking() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();
    fs::write(target.path().join("bashrc"), "old content").unwrap();

    let status = dot_with_dirs(&source, &target)
        .arg("link")
        .status()
        .expect("failed to run dot");
    assert!(status.success());

    let backups: Vec<_> = fs::read_dir(target.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("bashrc.bak."))
        .collect();
    assert_eq!(
        backups.len(),
        1,
        "expected exactly one backup file, found {:?}",
        backups
    );

    let backup_content = fs::read_to_string(target.path().join(&backups[0])).unwrap();
    assert_eq!(backup_content, "old content");

    let linked = fs::canonicalize(target.path().join("bashrc")).unwrap();
    let expected = fs::canonicalize(source.path().join("bashrc")).unwrap();
    assert_eq!(linked, expected);
}

#[test]
fn dry_run_does_not_touch_the_filesystem() {
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();
    fs::write(target.path().join("bashrc"), "old content").unwrap();

    let status = dot_with_dirs(&source, &target)
        .args(["--dry-run", "link"])
        .status()
        .expect("failed to run dot");
    assert!(status.success());

    assert_eq!(
        fs::read_to_string(target.path().join("bashrc")).unwrap(),
        "old content",
        "dry run must not overwrite the existing target file"
    );
    assert!(
        fs::symlink_metadata(target.path().join("bashrc"))
            .unwrap()
            .file_type()
            .is_file(),
        "dry run must not replace the target file with a symlink"
    );

    let backups: Vec<_> = fs::read_dir(target.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("bashrc.bak."))
        .collect();
    assert!(
        backups.is_empty(),
        "dry run must not create a backup file, found {:?}",
        backups
    );
}

#[test]
fn running_link_twice_does_not_create_a_second_backup() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();
    fs::write(target.path().join("bashrc"), "old content").unwrap();

    for _ in 0..2 {
        let status = dot_with_dirs(&source, &target)
            .arg("link")
            .status()
            .expect("failed to run dot");
        assert!(status.success());
    }

    let backups: Vec<_> = fs::read_dir(target.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("bashrc.bak."))
        .collect();
    assert_eq!(
        backups.len(),
        1,
        "re-linking an already-correct symlink should not create another backup, found {:?}",
        backups
    );
}

#[test]
fn does_not_leave_temporary_files_behind() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();

    let status = dot_with_dirs(&source, &target)
        .arg("link")
        .status()
        .expect("failed to run dot");
    assert!(status.success());

    let leftovers: Vec<_> = fs::read_dir(target.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("bashrc.dot-tmp"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "no temporary file should survive a successful link, found {:?}",
        leftovers
    );
}

#[test]
fn probing_for_symlink_support_leaves_nothing_behind() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();

    for args in [vec!["--dry-run", "link"], vec!["link"]] {
        let status = dot_with_dirs(&source, &target)
            .args(args)
            .status()
            .expect("failed to run dot");
        assert!(status.success());

        let probes: Vec<_> = fs::read_dir(target.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".dot-"))
            .collect();
        assert!(probes.is_empty(), "found {:?}", probes);
    }
}

// The counterpart of every skipped test above: this one only runs where
// symlinks are unavailable, which is the environment the check exists for.
#[test]
fn link_reports_missing_symlink_support_and_changes_nothing() {
    if symlinks_supported() {
        eprintln!("skipping: symlinks are supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "export FOO=1").unwrap();
    fs::write(target.path().join("bashrc"), "old content").unwrap();

    let output = dot_with_dirs(&source, &target)
        .arg("link")
        .output()
        .expect("failed to run dot");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot create symbolic links"),
        "expected a symlink support error, got {:?}",
        String::from_utf8_lossy(&output.stderr)
    );

    let entries: Vec<_> = fs::read_dir(target.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        entries,
        vec!["bashrc".to_string()],
        "the target directory must be left as it was"
    );
    assert_eq!(
        fs::read_to_string(target.path().join("bashrc")).unwrap(),
        "old content"
    );
}

#[test]
fn preserves_relative_link_to_source_without_backup() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let target = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir_in(target.path()).unwrap();
    let file = source.path().join("bashrc");
    fs::write(&file, "settings").unwrap();
    let relative = file.strip_prefix(target.path()).unwrap();
    let link = target.path().join("bashrc");
    symlink::symlink_file(relative, &link).unwrap();

    let preview = dot_with_dirs(&source, &target)
        .args(["--dry-run", "link"])
        .output()
        .unwrap();
    assert!(preview.status.success());
    assert!(preview.stdout.is_empty());

    assert!(
        dot_with_dirs(&source, &target)
            .arg("link")
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(fs::read_link(link).unwrap(), relative);
    assert_eq!(fs::read_dir(target.path()).unwrap().count(), 2);
}

#[test]
fn backs_up_and_replaces_relative_link_to_another_file() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    let file = source.path().join("bashrc");
    fs::write(&file, "new").unwrap();
    fs::write(target.path().join("previous"), "old").unwrap();
    let link = target.path().join("bashrc");
    symlink::symlink_file("previous", &link).unwrap();

    assert!(
        dot_with_dirs(&source, &target)
            .arg("link")
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(link.canonicalize().unwrap(), file.canonicalize().unwrap());
    let backup = fs::read_dir(target.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("bashrc.bak.")
        })
        .unwrap();
    assert_eq!(fs::read_to_string(backup).unwrap(), "old");
}

#[test]
fn rejects_identical_directories_before_linking() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bashrc");
    fs::write(&file, "original").unwrap();

    let output = dot_with_dirs(&dir, &dir).arg("link").output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("source and target directories must differ")
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "original");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn dry_run_rejects_identical_directories_with_default_paths() {
    let dir = tempfile::tempdir().unwrap();
    let output = common::dot()
        .current_dir(dir.path())
        .env("HOME", dir.path().join("."))
        .args(["--dry-run", "link"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("source and target directories must differ")
    );
}

#[test]
fn rejects_nested_target_before_linking_or_previewing() {
    let source = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir_in(source.path()).unwrap();
    fs::write(source.path().join("bashrc"), "settings").unwrap();

    for args in [&["link"][..], &["--dry-run", "link"][..]] {
        let output = dot_with_dirs(&source, &target).args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("target directory must not be inside the source directory")
        );
        assert_eq!(fs::read_dir(target.path()).unwrap().count(), 0);
    }
}

#[test]
fn allows_sibling_target_with_shared_name_prefix() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("config")).unwrap();
    fs::create_dir(root.path().join("config-old")).unwrap();
    let status = common::dot()
        .current_dir(root.path())
        .args([
            "--source",
            "config",
            "--target",
            "config-old",
            "--dry-run",
            "link",
        ])
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn leaves_unrelated_temporary_names_alone() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    let file = source.path().join("bashrc");
    fs::write(&file, "settings").unwrap();
    let destination = target.path().join("unrelated");
    let names = [".dot-symlink-probe", "bashrc.dot-tmp"];
    for name in names {
        symlink::symlink_file(&destination, target.path().join(name)).unwrap();
    }

    assert!(
        dot_with_dirs(&source, &target)
            .arg("link")
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(
        target.path().join("bashrc").canonicalize().unwrap(),
        file.canonicalize().unwrap()
    );
    for name in names {
        assert_eq!(
            fs::read_link(target.path().join(name)).unwrap(),
            destination
        );
    }
}

#[test]
fn explicit_target_works_without_home() {
    let (source, target) = source_and_target();
    fs::write(source.path().join("bashrc"), "settings").unwrap();

    let output = dot_with_dirs(&source, &target)
        .env_remove("HOME")
        .args(["--dry-run", "link"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("bashrc"));
}

#[test]
fn default_target_requires_home() {
    let source = tempfile::tempdir().unwrap();
    let output = common::dot()
        .current_dir(source.path())
        .env_remove("HOME")
        .args(["--dry-run", "link"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("HOME environment variable is not defined")
    );
}

#[test]
fn skips_source_symlinks_across_commands() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("settings");
    fs::write(&file, "settings").unwrap();
    let alias = source.path().join("alias");
    symlink::symlink_file(&file, &alias).unwrap();
    symlink::symlink_dir(outside.path(), source.path().join("directory")).unwrap();
    symlink::symlink_file(
        outside.path().join("missing"),
        source.path().join("dangling"),
    )
    .unwrap();

    let run = |args: &[&str]| {
        let output = dot_with_dirs(&source, &target).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
    };
    run(&["list"]);
    run(&["--dry-run", "link"]);
    run(&["link"]);
    run(&["check"]);
    assert_eq!(fs::read_dir(target.path()).unwrap().count(), 0);

    let linked = target.path().join("alias");
    symlink::symlink_file(&alias, &linked).unwrap();
    let backup = target.path().join("alias.bak.2025-01-02_03-04-05");
    fs::write(&backup, "old").unwrap();
    run(&["--dry-run", "unlink"]);
    run(&["unlink"]);
    run(&["backup", "list"]);
    run(&["--dry-run", "backup", "remove"]);
    run(&["backup", "remove"]);
    assert_eq!(fs::read_link(linked).unwrap(), alias);
    assert_eq!(fs::read_to_string(backup).unwrap(), "old");
}

mod common;

use common::{dot_with_dirs, source_and_target, symlinks_supported};
use std::fs;

#[test]
fn manages_nested_unicode_filenames() {
    if !symlinks_supported() {
        eprintln!("skipping: symlinks not supported in this environment");
        return;
    }
    let (source, target) = source_and_target();
    let run = |args: &[&str]| {
        let output = dot_with_dirs(&source, &target).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };

    let name = ".設定 файл 🚀";
    let source_dir = source.path().join("my config");
    let target_dir = target.path().join("my config");
    fs::create_dir(&source_dir).unwrap();
    fs::create_dir(&target_dir).unwrap();
    let file = source_dir.join(name);
    let linked = target_dir.join(name);
    fs::write(&file, "new").unwrap();
    fs::write(&linked, "old").unwrap();

    assert!(run(&["list"]).contains(name));
    assert!(run(&["--dry-run", "link"]).contains(name));
    assert_eq!(fs::read_to_string(&linked).unwrap(), "old");
    run(&["link"]);
    assert_eq!(linked.canonicalize().unwrap(), file.canonicalize().unwrap());
    run(&["check"]);

    let backup = run(&["backup", "list"]);
    assert!(backup.contains(&format!("{name}.bak.")));
    assert_eq!(fs::read_to_string(backup.trim_end()).unwrap(), "old");
    assert!(run(&["--dry-run", "backup", "remove"]).contains(backup.trim_end()));
    assert_eq!(run(&["backup", "list"]), backup);
    run(&["backup", "remove"]);
    assert!(!std::path::Path::new(backup.trim_end()).exists());

    assert!(run(&["--dry-run", "unlink"]).contains(name));
    assert!(linked.is_symlink());
    run(&["unlink"]);
    assert!(!linked.is_symlink());
    assert_eq!(fs::read_to_string(linked).unwrap(), "new");
}

#[test]
fn accepts_source_and_target_paths_with_spaces_and_unicode() {
    let source = tempfile::Builder::new()
        .prefix("設定 files ")
        .tempdir()
        .unwrap();
    let target = tempfile::Builder::new()
        .prefix("мои файлы 🚀 ")
        .tempdir()
        .unwrap();
    fs::write(source.path().join("bashrc"), "settings").unwrap();
    let output = dot_with_dirs(&source, &target)
        .args(["--dry-run", "link"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let plan = String::from_utf8(output.stdout).unwrap();
    for dir in [&source, &target] {
        let path = dir.path().canonicalize().unwrap().join("bashrc");
        assert!(plan.contains(path.to_str().unwrap()), "{plan}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn lists_unrepresentable_names_without_skipping_them() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let (source, target) = source_and_target();
    let file = source.path().join(OsStr::from_bytes(b"settings-\xff"));
    let backup = target
        .path()
        .join(OsStr::from_bytes(b"settings-\xff.bak.2025-01-02_03-04-05"));
    fs::write(&file, "new").unwrap();
    fs::write(&backup, "old").unwrap();

    for (args, path) in [(&["list"][..], file), (&["backup", "list"][..], backup)] {
        let output = dot_with_dirs(&source, &target).args(args).output().unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim_end(),
            path.canonicalize().unwrap().to_string_lossy()
        );
    }
}

use operations::link_operation::LinkFileOperation;
use operations::list_backup_operation::ListBackupOperation;
use operations::list_operation::ListFileOperation;
use operations::remove_backup_operation::RemoveBackupOperation;
use operations::unlink_operation::UnlinkFileOperation;
use utils::logged_operation::LoggedOperation;

use crate::environment::Environment;
use crate::handlers::operations::check_operation::CheckFileOperation;
use crate::handlers::utils::file_operation::{FileOperation, iterate_files};
use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::handlers::utils::symlink_support::check_symlink_support;
use crate::log::{LogLevel, Logger};

mod operations;
mod utils;

fn file_iteration_handler(
    environment: &Environment,
    logger: &Logger,
    dry_run: bool,
    operation: &dyn FileOperation,
) -> Result<(), String> {
    iterate_files(
        environment.source_directory(),
        &FileOperationContext::create(environment, logger, dry_run),
        operation,
    )
}

pub fn check(environment: &Environment, logger: &Logger) -> Result<(), String> {
    file_iteration_handler(
        environment,
        logger,
        false,
        &LoggedOperation::wrap(&CheckFileOperation {}),
    )
}

pub fn link(environment: &Environment, logger: &Logger, dry_run: bool) -> Result<(), String> {
    // only per file errors reach the log on their own, this one has to report itself
    if !dry_run && let Err(message) = check_symlink_support(environment.target_directory()) {
        logger.log(LogLevel::Error, &message);
        return Err(message);
    }
    file_iteration_handler(
        environment,
        logger,
        dry_run,
        &LoggedOperation::wrap(&LinkFileOperation {}),
    )
}

pub fn unlink(environment: &Environment, logger: &Logger, dry_run: bool) -> Result<(), String> {
    file_iteration_handler(
        environment,
        logger,
        dry_run,
        &LoggedOperation::wrap(&UnlinkFileOperation {}),
    )
}

pub fn list(environment: &Environment, logger: &Logger) -> Result<(), String> {
    file_iteration_handler(
        environment,
        logger,
        false,
        &LoggedOperation::wrap(&ListFileOperation {}),
    )
}

pub fn list_backup(environment: &Environment, logger: &Logger) -> Result<(), String> {
    file_iteration_handler(
        environment,
        logger,
        false,
        &LoggedOperation::wrap(&ListBackupOperation {}),
    )
}

pub fn remove_backup(
    environment: &Environment,
    logger: &Logger,
    dry_run: bool,
) -> Result<(), String> {
    file_iteration_handler(
        environment,
        logger,
        dry_run,
        &LoggedOperation::wrap(&RemoveBackupOperation {}),
    )
}

#[cfg(test)]
mod tests {
    use super::link;
    use crate::{environment::system_environment, log};
    use std::fs;

    fn run_link(source: &tempfile::TempDir, target: &tempfile::TempDir) -> Result<(), String> {
        let env = system_environment(
            &Some(source.path().to_owned()),
            &Some(target.path().to_owned()),
        )?;
        link(&env, &log::create(false), false)
    }

    #[test]
    fn occupied_probe_and_link_paths_preserve_existing_entries() {
        let pid = std::process::id();
        for name in [
            format!(".dot-symlink-probe-{pid}"),
            format!("bashrc.dot-tmp-{pid}"),
        ] {
            let source = tempfile::tempdir().unwrap();
            let target = tempfile::tempdir().unwrap();

            fs::write(source.path().join("bashrc"), "settings").unwrap();
            let file = target.path().join("bashrc");
            fs::write(&file, "original").unwrap();
            let occupied = target.path().join(&name);
            let destination = target.path().join("unrelated");
            if symlink::symlink_file(&destination, &occupied).is_err() {
                eprintln!("skipping: symlinks not supported in this environment");
                return;
            }

            let error = run_link(&source, &target).unwrap_err();
            assert!(error.contains(&name), "{error}");
            assert_eq!(fs::read_link(occupied).unwrap(), destination);
            assert_eq!(fs::read_to_string(file).unwrap(), "original");
            assert_eq!(fs::read_dir(target.path()).unwrap().count(), 2);
        }
    }

    #[test]
    fn occupied_temporary_file_preserves_existing_symlink() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();

        let file = source.path().join("bashrc");
        fs::write(&file, "settings").unwrap();
        let linked = target.path().join("bashrc");
        let other = target.path().join("other");
        fs::write(&other, "other").unwrap();
        if symlink::symlink_file(&other, &linked).is_err() {
            eprintln!("skipping: symlinks not supported in this environment");
            return;
        }
        let occupied = target
            .path()
            .join(format!("bashrc.dot-tmp-{}", std::process::id()));
        fs::write(&occupied, "original").unwrap();

        assert!(run_link(&source, &target).is_err());
        assert_eq!(fs::read_link(&linked).unwrap(), other);
        assert_eq!(fs::read_to_string(&occupied).unwrap(), "original");

        fs::remove_file(&linked).unwrap();
        symlink::symlink_file(&file, &linked).unwrap();
        run_link(&source, &target).unwrap();
        assert_eq!(fs::read_link(linked).unwrap(), file);
    }
}

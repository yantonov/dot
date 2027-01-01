use std::path::{Path, PathBuf};

use walkdir::DirEntry;

use crate::handlers::operations::backup::name_convention::get_backup_file_path;
use crate::handlers::utils::file_operation::FileOperation;
use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::handlers::utils::file_utils::{is_linked_to_source, target_path};

pub struct LinkFileOperation {}

fn get_temporary_link_path(target_file_path: &Path) -> PathBuf {
    let mut path = target_file_path.as_os_str().to_os_string();
    path.push(format!(".dot-tmp-{}", std::process::id()));
    path.into()
}

impl LinkFileOperation {
    fn create_backup_file(&self, target_path: &Path) -> Result<Option<PathBuf>, String> {
        if !target_path.exists() {
            return Ok(None);
        }

        let backup_file_path = get_backup_file_path(target_path);
        let backup_file_path_result = backup_file_path.clone();

        std::fs::copy(target_path, backup_file_path)
            .map(|_| Some(backup_file_path_result))
            .map_err(|e| e.to_string())
    }

    fn describe_plan(
        &self,
        context: &FileOperationContext<'_>,
        target_file_path: &Path,
        source_file_path: &Path,
    ) {
        if target_file_path.exists() {
            let backup_file_path = get_backup_file_path(target_file_path);
            context.logger().log_dry_run_plan(&format!(
                "would back up {} to {}, then link it to {}",
                target_file_path.display(),
                backup_file_path.display(),
                source_file_path.display()
            ));
        } else {
            context.logger().log_dry_run_plan(&format!(
                "would link {} to {}",
                target_file_path.display(),
                source_file_path.display()
            ));
        }
    }

    fn create_parent_directory(&self, target_file_path: &Path) -> Result<(), String> {
        let target_file_path_parent_dir = target_file_path
            .parent()
            .ok_or("cannot get parent directory")?;
        if !target_file_path_parent_dir.exists() {
            std::fs::create_dir_all(target_file_path_parent_dir).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    // The symlink is built next to the target and only then moved onto it, so that
    // a failure to create it (a missing privilege, for instance) leaves whatever
    // the target already was untouched, instead of deleting it first and having
    // nothing to put back.
    fn create_temporary_link(
        &self,
        target_file_path: &Path,
        source_file_path: &Path,
    ) -> Result<PathBuf, String> {
        let temporary_link_path = get_temporary_link_path(target_file_path);
        symlink::symlink_file(source_file_path, &temporary_link_path)
            .map_err(|e| format!("{}: {}", temporary_link_path.display(), e))?;
        Ok(temporary_link_path)
    }

    fn discard(&self, temporary_link_path: &Path, backup_file_path: &Option<PathBuf>) {
        let _ = std::fs::remove_file(temporary_link_path);
        if let Some(backup_file) = backup_file_path {
            let _ = std::fs::remove_file(backup_file);
        }
    }
}

impl FileOperation for LinkFileOperation {
    fn call(&self, context: &FileOperationContext<'_>, entry: &DirEntry) -> Result<(), String> {
        let target_file_pathbuf = target_path(context, entry)?;
        let target_file_path = target_file_pathbuf.as_path();
        let source_file_path = entry.path();

        if is_linked_to_source(target_file_path, source_file_path) {
            return Ok(());
        }

        if context.dry_run() {
            self.describe_plan(context, target_file_path, source_file_path);
            return Ok(());
        }

        self.create_parent_directory(target_file_path)?;

        let temporary_link_path = self.create_temporary_link(target_file_path, source_file_path)?;

        let backup_file_path = match self.create_backup_file(target_file_path) {
            Ok(backup_file_path) => backup_file_path,
            Err(e) => {
                self.discard(temporary_link_path.as_path(), &None);
                return Err(e);
            }
        };

        match std::fs::rename(temporary_link_path.as_path(), target_file_path) {
            Ok(_) => Ok(()),
            Err(e) => {
                self.discard(temporary_link_path.as_path(), &backup_file_path);
                Err(e.to_string())
            }
        }
    }
}

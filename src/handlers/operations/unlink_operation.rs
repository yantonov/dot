use std::fs;

use walkdir::DirEntry;

use crate::handlers::utils::file_operation::FileOperation;
use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::handlers::utils::file_utils::{is_linked_to_source, target_path};

pub struct UnlinkFileOperation {}

impl FileOperation for UnlinkFileOperation {
    fn call(&self, context: &FileOperationContext, entry: &DirEntry) -> Result<(), String> {
        let target_file_pathbuf = target_path(context, entry)?;
        let target_file_path = target_file_pathbuf.as_path();
        let source_file_path = entry.path();

        if !is_linked_to_source(target_file_path, source_file_path) {
            return Ok(());
        }

        if context.dry_run() {
            context.logger().log_dry_run_plan(&format!(
                "would replace symlink {} with a regular copy of {}",
                target_file_path.display(),
                source_file_path.display()
            ));
            return Ok(());
        }

        // A fresh directory keeps the copy on the target filesystem and prevents
        // fs::copy from overwriting an existing file or following a stale symlink.
        let staging =
            target_file_path.with_file_name(format!(".dot-unlink-{}", std::process::id()));
        #[cfg(unix)]
        let created = {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&staging)
        };
        #[cfg(not(unix))]
        let created = fs::create_dir(&staging);
        created.map_err(|e| e.to_string())?;
        let copy = staging.join("copy");
        let result =
            fs::copy(source_file_path, &copy).and_then(|_| fs::rename(&copy, target_file_path));
        if result.is_err() {
            let _ = fs::remove_file(&copy);
        }
        result
            .and(fs::remove_dir(&staging))
            .map_err(|e| e.to_string())
    }
}

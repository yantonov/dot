use walkdir::{DirEntry, WalkDir};

use crate::handlers::operations::backup::name_convention::is_backup_file;
use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::handlers::utils::file_utils::target_path;

pub fn list_backup_files(
    context: &FileOperationContext,
    entry: &DirEntry,
) -> Result<Vec<DirEntry>, String> {
    let target_file_pathbuf = target_path(context, entry)?;
    let target_file_path = target_file_pathbuf.as_path();
    let target_file_directory = target_file_path
        .parent()
        .ok_or("cannot get parent directory")?;

    Ok(WalkDir::new(target_file_directory)
        .max_depth(1)
        .sort_by(|a, b| a.file_name().cmp(b.file_name()))
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|candidate| is_backup_file(entry.file_name(), candidate.file_name()))
        .collect())
}

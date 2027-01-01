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

    let mut files = Vec::new();
    for candidate in WalkDir::new(target_file_directory)
        .max_depth(1)
        .sort_by_file_name()
    {
        let candidate = match candidate {
            Ok(candidate) => candidate,
            Err(error)
                if error.depth() == 0
                    && error
                        .io_error()
                        .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                return Ok(Vec::new());
            }
            Err(error) => return Err(error.to_string()),
        };
        if is_backup_file(entry.file_name(), candidate.file_name()) {
            files.push(candidate);
        }
    }
    Ok(files)
}

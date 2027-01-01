use std::path::{Path, PathBuf};

use crate::handlers::utils::file_operation_context::FileOperationContext;
use walkdir::DirEntry;

pub fn target_path(context: &FileOperationContext, entry: &DirEntry) -> Result<PathBuf, String> {
    let file_name = entry
        .path()
        .strip_prefix(context.source_directory())
        .map_err(|_| "cannot strip prefix")?;
    Ok(context.target_directory().join(file_name))
}

pub fn is_linked_to_source(target: &Path, source: &Path) -> bool {
    target.is_symlink()
        && target
            .canonicalize()
            .is_ok_and(|destination| source.canonicalize().is_ok_and(|path| path == destination))
}

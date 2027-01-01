use crate::handlers::utils::file_operation::FileOperation;
use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::handlers::utils::file_utils::{is_linked_to_source, target_path};
use walkdir::DirEntry;

pub struct CheckFileOperation {}

impl FileOperation for CheckFileOperation {
    fn call(&self, context: &FileOperationContext<'_>, entry: &DirEntry) -> Result<(), String> {
        match is_linked_to_source(&target_path(context, entry)?, entry.path()) {
            true => Ok(()),
            false => Err("symlink does not exist".to_string()),
        }
    }
}

use std::path::Path;

use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::log::LogLevel;
use walkdir::{DirEntry, WalkDir};

pub trait FileOperation {
    fn call(&self, context: &FileOperationContext<'_>, entry: &DirEntry) -> Result<(), String>;
}

pub fn iterate_files(
    root: &Path,
    context: &FileOperationContext<'_>,
    file_operation: &dyn FileOperation,
) -> Result<(), String> {
    let mut result = Ok(());
    for entry in WalkDir::new(root).sort_by_file_name() {
        match entry {
            Ok(entry) if !entry.file_type().is_file() => continue,
            Ok(entry) => {
                if let Err(message) = file_operation.call(context, &entry) {
                    result = Err(message);
                }
            }
            Err(error) => {
                let message = error.to_string();
                context.logger().log(LogLevel::Error, &message);
                result = Err(message);
            }
        }
    }
    result
}

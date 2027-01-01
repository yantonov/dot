use crate::handlers::utils::file_operation::FileOperation;
use crate::handlers::utils::file_operation_context::FileOperationContext;
use walkdir::DirEntry;

pub struct ListFileOperation {}

impl FileOperation for ListFileOperation {
    fn call(&self, _: &FileOperationContext, entry: &DirEntry) -> Result<(), String> {
        println!("{}", entry.path().display());
        Ok(())
    }
}

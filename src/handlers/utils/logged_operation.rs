use walkdir::DirEntry;

use crate::handlers::utils::file_operation::FileOperation;
use crate::handlers::utils::file_operation_context::FileOperationContext;
use crate::log::{LogLevel, green};

pub struct LoggedOperation<'a> {
    operation: &'a dyn FileOperation,
}

impl FileOperation for LoggedOperation<'_> {
    fn call(&self, context: &FileOperationContext<'_>, entry: &DirEntry) -> Result<(), String> {
        let result = self.operation.call(context, entry);
        let entry_path_str = entry.path().to_str().ok_or("cannot get file name")?;
        if let Err(e) = &result {
            context
                .logger()
                .log(LogLevel::Error, &format!("{} - {}", entry_path_str, e))
        } else if !context.dry_run() {
            context.logger().log(
                LogLevel::Info,
                &format!("[{}] - {}", green("Ok"), entry_path_str),
            )
        }
        result
    }
}

impl LoggedOperation<'_> {
    pub fn wrap<'a>(operation: &'a dyn FileOperation) -> LoggedOperation<'a> {
        LoggedOperation { operation }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::ffi::OsString;
    use std::fs;
    use std::path::Path;

    use tempfile::TempDir;
    use walkdir::{DirEntry, WalkDir};

    use super::*;
    use crate::environment::system_environment;
    use crate::log;

    struct RecordingOperation {
        result: Result<(), String>,
        calls: Cell<usize>,
    }

    impl RecordingOperation {
        fn returning(result: Result<(), String>) -> RecordingOperation {
            RecordingOperation {
                result,
                calls: Cell::new(0),
            }
        }
    }

    impl FileOperation for RecordingOperation {
        fn call(
            &self,
            _context: &FileOperationContext<'_>,
            _entry: &DirEntry,
        ) -> Result<(), String> {
            self.calls.set(self.calls.get() + 1);
            self.result.clone()
        }
    }

    fn entry_of(path: &Path) -> DirEntry {
        WalkDir::new(path)
            .into_iter()
            .next()
            .expect("walkdir yields the root")
            .expect("root entry is readable")
    }

    fn run(
        operation: &RecordingOperation,
        entry_path: &Path,
        verbose: bool,
        dry_run: bool,
    ) -> Result<(), String> {
        let source = TempDir::new().expect("source tempdir");
        let target = TempDir::new().expect("target tempdir");
        let env = system_environment(
            &Some(source.path().to_path_buf()),
            &Some(target.path().to_path_buf()),
        )
        .expect("environment");
        let logger = log::create(verbose);
        let context = FileOperationContext::create(&env, &logger, dry_run);
        LoggedOperation::wrap(operation).call(&context, &entry_of(entry_path))
    }

    fn file_in(dir: &TempDir, name: &str) -> std::path::PathBuf {
        let path = dir.path().join(name);
        fs::write(&path, "content").expect("write file");
        path
    }

    #[test]
    fn success_is_reported_and_returned() {
        let dir = TempDir::new().expect("tempdir");
        let path = file_in(&dir, "linked.txt");
        let operation = RecordingOperation::returning(Ok(()));

        assert_eq!(run(&operation, &path, true, false), Ok(()));
        assert_eq!(operation.calls.get(), 1);
    }

    #[test]
    fn failure_is_returned_unchanged() {
        let dir = TempDir::new().expect("tempdir");
        let path = file_in(&dir, "failed.txt");
        let operation = RecordingOperation::returning(Err("boom".to_string()));

        assert_eq!(
            run(&operation, &path, false, false),
            Err("boom".to_string())
        );
        assert_eq!(operation.calls.get(), 1);
    }

    #[test]
    fn dry_run_still_runs_and_returns_the_operation_result() {
        let dir = TempDir::new().expect("tempdir");
        let path = file_in(&dir, "planned.txt");
        let operation = RecordingOperation::returning(Ok(()));

        assert_eq!(run(&operation, &path, true, true), Ok(()));
        assert_eq!(operation.calls.get(), 1);
    }

    #[cfg(unix)]
    fn non_utf8_name() -> OsString {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(vec![b'x', 0xff])
    }

    #[cfg(windows)]
    fn non_utf8_name() -> OsString {
        use std::os::windows::ffi::OsStringExt;
        // an unpaired surrogate has no UTF-8 encoding
        OsString::from_wide(&[b'x' as u16, 0xd800])
    }

    #[test]
    fn path_that_is_not_utf8_reports_a_file_name_error() {
        let dir = TempDir::new().expect("tempdir");
        let subdirectory = dir.path().join(non_utf8_name());
        fs::create_dir(&subdirectory).expect("create directory");
        let path = subdirectory.join("file.txt");
        fs::write(&path, "content").expect("write file");
        let operation = RecordingOperation::returning(Ok(()));

        assert_eq!(
            run(&operation, &path, false, false),
            Err("cannot get file name".to_string())
        );
    }
}

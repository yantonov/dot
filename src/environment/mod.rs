use std::env;
use std::path::{Path, PathBuf};

pub struct Environment {
    source_directory: PathBuf,
    target_directory: PathBuf,
}

impl Environment {
    pub fn source_directory(&self) -> &Path {
        &self.source_directory
    }

    pub fn target_directory(&self) -> &Path {
        &self.target_directory
    }
}

struct DefaultEnvironment {}

impl DefaultEnvironment {
    fn source_directory(&self) -> Result<PathBuf, String> {
        env::current_dir().map_err(|_| "cannot get current directory".to_string())
    }

    fn target_directory(&self) -> Result<PathBuf, String> {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| "HOME environment variable is not defined".to_string())
    }
}

pub fn system_environment(
    source: &Option<PathBuf>,
    target: &Option<PathBuf>,
) -> Result<Environment, String> {
    let default_env = DefaultEnvironment {};
    Ok(Environment {
        source_directory: match source {
            Some(path) => path.clone(),
            None => default_env.source_directory()?,
        },
        target_directory: match target {
            Some(path) => path.clone(),
            None => default_env.target_directory()?,
        },
    })
}

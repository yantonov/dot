use crate::environment::{Environment, system_environment};
use clap::Parser;
use std::fs;
use std::path::PathBuf;

// The commit is baked in by build.rs, so --version names the exact source the
// binary was built from without the version number alone having to be enough.
const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (", env!("GIT_HASH"), ")");

#[derive(Parser)]
#[clap(version = VERSION)]
struct Opts {
    #[clap(short, long, help = "Verbose output")]
    verbose: bool,
    #[clap(long, help = "Show what would be done, without making changes")]
    dry_run: bool,
    #[clap(subcommand)]
    command: Command,
    #[clap(short, long, help = "Repository/source path")]
    source: Option<PathBuf>,
    #[clap(short, long, help = "Target path")]
    target: Option<PathBuf>,
}

#[derive(Parser)]
pub enum Command {
    #[clap(
        about = "create symbolic links, backup files will be generated",
        display_order = 0
    )]
    Link(Link),
    #[clap(
        about = "remove symbolic links, and use regular files",
        display_order = 1
    )]
    Unlink(Unlink),
    #[clap(
        about = "list regular files recursively in the source directory",
        display_order = 2
    )]
    List(List),
    #[clap(about = "backup commands", display_order = 3)]
    Backup(Backup),
    #[clap(about = "check that all links exists", display_order = 4)]
    Check(Check),
}

#[derive(Parser)]
pub struct Link {}

#[derive(Parser)]
pub struct Unlink {}

#[derive(Parser)]
pub struct List {}

#[derive(Parser)]
pub struct Backup {
    #[clap(subcommand)]
    subcommand: BackupSubcommand,
}

impl Backup {
    pub fn backup_subcommand(&self) -> &BackupSubcommand {
        &self.subcommand
    }
}

#[derive(Parser)]
pub enum BackupSubcommand {
    #[clap(about = "list backup files", display_order = 0)]
    List(ListBackup),
    #[clap(about = "remove backup files", display_order = 1)]
    Remove(RemoveBackup),
}

#[derive(Parser)]
pub struct ListBackup {}

#[derive(Parser)]
pub struct RemoveBackup {}

#[derive(Parser)]
pub struct Check {}

pub struct Arguments {
    args: Opts,
}

fn validate_dir(path: &Option<PathBuf>, title: &str) -> Result<Option<PathBuf>, String> {
    match path {
        None => Ok(None),
        Some(p) => {
            if !p.exists() {
                Err(format!(
                    "Path '{}' '{}' does not exists",
                    title,
                    p.display()
                ))
            } else if !p.is_dir() {
                Err(format!(
                    "Path '{}' '{}' is not a directory",
                    title,
                    p.display()
                ))
            } else {
                let canonical_path_buf = fs::canonicalize(p)
                    .map_err(|_| format!("cannot canonicalize '{}', '{}'", title, p.display()))?;
                Ok(Some(canonical_path_buf))
            }
        }
    }
}

impl Arguments {
    pub fn command(&self) -> &Command {
        &self.args.command
    }

    pub fn verbose(&self) -> bool {
        self.args.verbose
    }

    pub fn dry_run(&self) -> bool {
        self.args.dry_run
    }

    pub fn target_directory(&self) -> Result<Option<PathBuf>, String> {
        validate_dir(&self.args.target, "target directory")
    }

    pub fn source_directory(&self) -> Result<Option<PathBuf>, String> {
        validate_dir(&self.args.source, "source directory")
    }
}

pub fn arguments() -> Arguments {
    Arguments {
        args: Opts::parse(),
    }
}

pub fn environment(args: &Arguments) -> Result<Environment, String> {
    let source_directory = args.source_directory()?;
    let target_directory = args.target_directory()?;
    let env = system_environment(&source_directory, &target_directory)?;
    if matches!(args.command(), Command::Link(_)) {
        let source = fs::canonicalize(env.source_directory()).map_err(|e| e.to_string())?;
        let target = fs::canonicalize(env.target_directory()).map_err(|e| e.to_string())?;
        if source == target {
            return Err(format!(
                "source and target directories must differ: {}",
                source.display()
            ));
        }
        if target.starts_with(&source) {
            return Err(format!(
                "target directory must not be inside the source directory: {}",
                target.display()
            ));
        }
    }
    Ok(env)
}

use std::io::IsTerminal;

pub struct Logger {
    verbose: bool,
}

pub enum LogLevel {
    Info,
    Error,
}

impl Logger {
    pub fn log_dry_run_plan(&self, message: &str) {
        self.log(LogLevel::Info, &format!("[DRY RUN] {}", message));
    }

    pub fn log(&self, level: LogLevel, message: &str) {
        match level {
            LogLevel::Info => {
                if self.verbose {
                    println!(" {message}");
                }
            }
            LogLevel::Error => {
                eprintln!("{} {message}", colorize("31", "[Error]", std::io::stderr()))
            }
        }
    }
}

pub fn create(verbose: bool) -> Logger {
    Logger { verbose }
}

// A hand-rolled ANSI wrapper instead of a color crate: only two tokens ever
// need coloring, and clap already links its own terminal-color handling for
// its help/error output, so a second full color crate would be redundant.
fn colorize(code: &str, text: &str, stream: impl IsTerminal) -> String {
    if stream.is_terminal() {
        format!("\x1b[{}m{}\x1b[0m", code, text)
    } else {
        text.to_string()
    }
}

pub fn green(text: &str) -> String {
    colorize("32", text, std::io::stdout())
}

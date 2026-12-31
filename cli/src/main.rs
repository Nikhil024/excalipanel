//! See `lib.rs`. This only connects it with what's around it.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let env = |k: &str| std::env::var(k).ok();
    let here = std::env::current_dir().unwrap_or_default();
    let plain = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) || std::env::var("TERM").is_ok_and(|t| t == "dumb");
    let around = excalipanel_cli::Around { env: &env, here: &here, color: std::io::stdout().is_terminal() && !plain };
    let said = excalipanel_cli::run(&args, &around);
    // whoever reads it may have seen enough, as with `| head`
    let _ = std::io::stdout().write_all(said.out.as_bytes());
    if !said.err.is_empty() {
        let _ = writeln!(std::io::stderr(), "{}", said.err);
    }
    ExitCode::from(said.code)
}

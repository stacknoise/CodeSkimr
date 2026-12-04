//! The egress proxy program of level 2 in a container (ADR 0138).

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    match codeskimr_egress::run(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            let _ignored = writeln!(std::io::stderr(), "{text}");
            ExitCode::FAILURE
        }
    }
}

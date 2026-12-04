//! The egress proxy program of level 2 in a container (ADR 0138).

use std::process::ExitCode;

fn main() -> ExitCode {
    match codeskimr_egress::run(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            codeskimr_egress::report_failure(text);
            ExitCode::FAILURE
        }
    }
}

//! Run every test binary in a directory: CI's test stage on each system (`Makefile.ci`, `.github/workflows/ci.yml`).
//!
//! `suite DIR` runs each file in DIR in name order, its output as it comes, and fails if any of them fails.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir] = args.as_slice() else {
        eprintln!("usage: suite DIR");
        return ExitCode::FAILURE;
    };
    match run(Path::new(dir)) {
        Ok(failed) if failed.is_empty() => {
            println!("suite: every test passes");
            ExitCode::SUCCESS
        }
        Ok(failed) => {
            for name in failed {
                eprintln!("suite: FAILED {name}");
            }
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("suite: {dir}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The names of the binaries in `dir` that failed; an error if it holds none.
fn run(dir: &Path) -> io::Result<Vec<String>> {
    let mut binaries = std::fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<PathBuf>>>()?;
    binaries.retain(|path| path.is_file());
    binaries.sort();
    if binaries.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no test binaries"));
    }
    let mut failed = Vec::new();
    for binary in &binaries {
        let name = binary.file_name().unwrap_or_default().to_string_lossy();
        println!("=== {name}");
        match Command::new(binary).status() {
            Ok(status) if status.success() => {}
            Ok(status) => failed.push(format!("{name} ({status})")),
            Err(e) => failed.push(format!("{name} (did not start: {e})")),
        }
    }
    Ok(failed)
}

//! The release ZIP: packs it reproducibly and holds it to both rule sets it ships under.
//!
//! The jam: joinaigamejam.com/#/rules, "Prepare a build for review".
//! itch.io HTML5, because the same ZIP is the itch.io page's browser game: itch.io/docs/creators/html5.
//! If the game moves to a Windows download, the itch.io HTML5 limits go.
//!
//! `jamzip pack OUT NAME=PATH...` writes OUT with each PATH stored as NAME, then checks it.
//! `jamzip check ZIP` checks a ZIP, such as the one itch.io serves.

use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

const JAM: &str = "jam";
const ITCH: &str = "itch.io HTML5";
const MIB: u64 = 1 << 20;
/// itch.io states its limits in MB; read as decimal, the stricter reading.
const MB: u64 = 1_000_000;
const ARCHIVE_SUFFIXES: [&str; 11] = [
    "zip", "rar", "7z", "tar", "gz", "tgz", "bz2", "xz", "zst", "cab", "jar",
];

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let run = match args.as_slice() {
        [cmd, out, entries @ ..] if cmd == "pack" && !entries.is_empty() => {
            pack(Path::new(out), entries).and_then(|()| check(Path::new(out)))
        }
        [cmd, zip] if cmd == "check" => check(Path::new(zip)),
        _ => Err("usage: jamzip pack OUT NAME=PATH... | jamzip check ZIP".into()),
    };
    match run {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("jamzip: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Same inputs, same bytes: entries sorted by name, one fixed timestamp, fixed permissions.
fn pack(out: &Path, entries: &[String]) -> Result<()> {
    let mut entries = entries
        .iter()
        .map(|e| e.split_once('=').ok_or(format!("{e}: not NAME=PATH")))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_unstable();
    let mut zip = ZipWriter::new(File::create(out)?);
    for (name, path) in entries {
        let executable = Path::new(name)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"));
        let mode = if executable { 0o755 } else { 0o644 };
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(9))
            .last_modified_time(DateTime::default())
            .unix_permissions(mode);
        zip.start_file(name, options)?;
        io::copy(&mut File::open(path)?, &mut zip)?;
    }
    zip.finish()?.flush()?;
    Ok(())
}

/// What the limits measure.
#[derive(Clone, Copy)]
enum Measure {
    Compressed,
    Unpacked,
    LargestFile,
    Entries,
    Files,
    LongestPath,
}

/// Each limit: what it measures, the most it allows, whose rule it is.
const LIMITS: [(&str, Measure, u64, &str); 8] = [
    ("compressed", Measure::Compressed, 512 * MIB, JAM),
    ("unpacked", Measure::Unpacked, 2048 * MIB, JAM),
    ("unpacked", Measure::Unpacked, 500 * MB, ITCH),
    ("largest file", Measure::LargestFile, 512 * MIB, JAM),
    ("largest file", Measure::LargestFile, 200 * MB, ITCH),
    ("entries", Measure::Entries, 10_000, JAM),
    ("files", Measure::Files, 1_000, ITCH),
    ("longest path", Measure::LongestPath, 240, ITCH),
];

/// What a ZIP holds, as the limits measure it, and the rules its entries break.
#[derive(Default)]
struct Contents {
    compressed: u64,
    unpacked: u64,
    largest_file: u64,
    entries: u64,
    files: u64,
    longest_path: u64,
    errors: Vec<String>,
}

impl Contents {
    fn read(bytes: &[u8]) -> Result<Contents> {
        let mut archive = ZipArchive::new(io::Cursor::new(bytes))?;
        let mut c = Contents {
            compressed: bytes.len() as u64,
            entries: archive.len() as u64,
            ..Contents::default()
        };
        let mut has_index = false;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let name = entry.name()?.into_owned();
            c.longest_path = c.longest_path.max(name.chars().count() as u64);
            has_index |= name == "index.html";
            if entry.encrypted() {
                c.errors.push(format!("{name}: encrypted ({JAM})"));
            }
            let method = entry.compression();
            if !matches!(
                method,
                CompressionMethod::Stored | CompressionMethod::Deflated
            ) {
                c.errors
                    .push(format!("{name}: {method:?}, not stored or deflate ({JAM})"));
            }
            let suffix = Path::new(&name)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if ARCHIVE_SUFFIXES.contains(&suffix.to_ascii_lowercase().as_str()) {
                c.errors
                    .push(format!("{name}: an archive inside the archive ({JAM})"));
            }
            if entry.is_dir() {
                continue;
            }
            // Reading every entry to its end verifies its CRC.
            if let Err(e) = io::copy(&mut entry, &mut io::sink()) {
                c.errors.push(format!("{name}: {e}"));
            }
            c.files += 1;
            c.unpacked += entry.size();
            c.largest_file = c.largest_file.max(entry.size());
        }
        if !has_index {
            c.errors.push(format!("no index.html at the root ({ITCH})"));
        }
        Ok(c)
    }

    fn measure(&self, m: Measure) -> u64 {
        match m {
            Measure::Compressed => self.compressed,
            Measure::Unpacked => self.unpacked,
            Measure::LargestFile => self.largest_file,
            Measure::Entries => self.entries,
            Measure::Files => self.files,
            Measure::LongestPath => self.longest_path,
        }
    }
}

fn show(m: Measure, n: u64) -> String {
    match m {
        Measure::Compressed | Measure::Unpacked | Measure::LargestFile => {
            #[expect(clippy::cast_precision_loss, reason = "display only")]
            let mib = n as f64 / MIB as f64;
            format!("{mib:.2} MiB")
        }
        Measure::Entries | Measure::Files | Measure::LongestPath => n.to_string(),
    }
}

/// Prints the headroom against every limit and the SHA-256; false if any rule is broken.
fn check(path: &Path) -> Result<bool> {
    let mut bytes = Vec::new();
    File::open(path)?.read_to_end(&mut bytes)?;
    let mut contents = Contents::read(&bytes)?;

    println!("{}", path.display());
    for (what, m, limit, rules) in LIMITS {
        let used = contents.measure(m);
        #[expect(clippy::cast_precision_loss, reason = "display only")]
        let share = used as f64 / limit as f64 * 100.0;
        let (used, limit_shown) = (show(m, used), show(m, limit));
        println!("  {what:<13} {used:>11} of {limit_shown:>12}  {share:5.1}%  {rules}");
        if share > 100.0 {
            contents.errors.push(format!(
                "{what} {used} is over the {rules} limit of {limit_shown}"
            ));
        }
    }
    let sha = Sha256::digest(&bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        });
    println!("  sha256 {sha}");
    for e in &contents.errors {
        eprintln!("FAIL {e}");
    }
    Ok(contents.errors.is_empty())
}

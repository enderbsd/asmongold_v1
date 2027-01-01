use std::fs;
use std::path::{Path, PathBuf};

use bevy::log::warn;

/// Save and settings directory, optionally overridden by `SUPERMAAM_CONFIG`.
pub(crate) fn directory() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    var("SUPERMAAM_CONFIG")
        .map(PathBuf::from)
        .or_else(|| Some(dirs::config_dir()?.join("supermaam")))
}

pub(crate) fn path(file: &str) -> Option<PathBuf> {
    Some(directory()?.join(file))
}

#[must_use]
pub fn value_in<'a>(settings: &'a str, name: &str) -> Option<&'a str> {
    settings
        .lines()
        .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix('='))
        .map(str::trim)
}

#[must_use]
pub fn with_value(settings: &str, name: &str, value: Option<&str>) -> String {
    let is_it = |line: &str| value_in(line, name).is_some();
    let mut lines: Vec<String> = settings
        .lines()
        .filter(|line| !is_it(line))
        .map(str::to_owned)
        .collect();
    lines.extend(value.map(|value| format!("{name}={value}")));
    lines.push(String::new());
    lines.join("\n")
}

/// The file's text: empty where there is no file yet.
pub(crate) fn read(path: &Path) -> std::io::Result<String> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        read => read,
    }
}

pub(crate) fn write(path: &Path, text: &str) -> std::io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write(path, text)
}

pub fn get(name: &str) -> Option<String> {
    let path = path("settings")?;
    match read(&path) {
        Ok(settings) => value_in(&settings, name).map(str::to_owned),
        Err(e) => {
            warn!("settings: {}: {e}", path.display());
            None
        }
    }
}

pub fn keep(name: &str, value: Option<&str>) {
    let Some(path) = path("settings") else {
        warn!("settings: nowhere to keep them (no HOME)");
        return;
    };
    let kept = read(&path).and_then(|settings| write(&path, &with_value(&settings, name, value)));
    if let Err(e) = kept {
        warn!("settings: {}: {e}", path.display());
    }
}

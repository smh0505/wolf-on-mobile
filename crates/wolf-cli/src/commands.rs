//! `wolf-cli commands`: histogram of event command codes across a game's maps.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::Context;
use serde_json::{json, Value};
use wolf_formats::{known_command_name, RawCommand};

/// Result of scanning a game.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Files parsed successfully.
    pub parsed: Vec<PathBuf>,
    /// Files that failed, with the error.
    pub failures: Vec<(PathBuf, String)>,
    /// Command code to number of uses.
    pub codes: BTreeMap<i32, usize>,
}

impl Report {
    pub(crate) fn to_json(&self) -> Value {
        json!({
            "files_parsed": self.parsed.len(),
            "failures": self.failures.iter()
                .map(|(p, e)| json!({ "file": p.display().to_string(), "error": e }))
                .collect::<Vec<_>>(),
            "codes": self.codes.iter()
                .map(|(code, n)| json!({ "code": code, "count": n, "name": known_command_name(*code) }))
                .collect::<Vec<_>>(),
        })
    }

    pub(crate) fn write_table(&self, out: &mut impl Write) -> std::io::Result<()> {
        writeln!(out, "{:>6}  {:>6}  name", "code", "count")?;
        for (code, n) in &self.codes {
            let name = known_command_name(*code).unwrap_or("?");
            writeln!(out, "{code:>6}  {n:>6}  {name}")?;
        }
        let total: usize = self.codes.values().sum();
        let unnamed = self
            .codes
            .keys()
            .filter(|c| known_command_name(**c).is_none())
            .count();
        writeln!(
            out,
            "\n{} file(s) parsed, {} failed; {total} commands, {} distinct codes, {unnamed} not yet verified",
            self.parsed.len(),
            self.failures.len(),
            self.codes.len(),
        )?;
        for (path, err) in &self.failures {
            writeln!(out, "FAILED {}: {err}", path.display())?;
        }
        Ok(())
    }

    fn add(&mut self, commands: &[RawCommand]) {
        for c in commands {
            *self.codes.entry(c.code()).or_default() += 1;
        }
    }
}

/// Scans every `.mps` file under the game's `Data/MapData` and `Data/BasicData/CommonEvent.dat`.
pub(crate) fn scan_game(game_dir: &Path) -> anyhow::Result<Report> {
    let data = find_child(game_dir, "Data").unwrap_or_else(|| game_dir.to_path_buf());
    let map_dir = find_child(&data, "MapData")
        .with_context(|| format!("no MapData folder in {}", data.display()))?;

    let mut files: Vec<PathBuf> = std::fs::read_dir(&map_dir)
        .with_context(|| format!("reading {}", map_dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mps")))
        .collect();
    files.sort();

    let mut report = Report::default();
    for path in files {
        let parsed = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|d| wolf_formats::parse_map(&d).map_err(|e| e.to_string()));
        match parsed {
            Ok(map) => {
                for page in map.events.iter().flat_map(|e| &e.pages) {
                    report.add(&page.commands);
                }
                report.parsed.push(path);
            }
            Err(e) => report.failures.push((path, e)),
        }
    }

    if let Some(path) =
        find_child(&data, "BasicData").and_then(|d| find_file(&d, "CommonEvent.dat"))
    {
        let parsed = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|d| wolf_formats::parse_common_events(&d).map_err(|e| e.to_string()));
        match parsed {
            Ok(file) => {
                for event in &file.events {
                    report.add(&event.commands);
                }
                report.parsed.push(path);
            }
            Err(e) => report.failures.push((path, e)),
        }
    }
    Ok(report)
}

/// Finds a file in `dir` by name, ignoring case.
fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name) && e.path().is_file())
        .map(|e| e.path())
}

/// Finds a direct child folder by name, ignoring case (game folders come from Windows).
fn find_child(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name) && e.path().is_dir())
        .map(|e| e.path())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m1_routes_histogram() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/m1-routes");
        let report = scan_game(&dir).unwrap();
        // Map000.mps and CommonEvent.dat.
        assert_eq!(report.parsed.len(), 2);
        assert!(report.failures.is_empty());
        let codes: Vec<(i32, usize)> = report.codes.into_iter().collect();
        // Map: m0's message + erase + end, tile event end, move + variable + end, two pages
        // (5 ends); CommonEvent.dat: 11 empty common events, one end each.
        assert_eq!(codes, [(0, 16), (101, 3), (121, 1), (173, 1), (201, 1)]);
    }

    #[test]
    fn accepts_data_folder_directly() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/m0-hello/Data");
        assert_eq!(scan_game(&dir).unwrap().parsed.len(), 2);
    }

    #[test]
    fn table_output() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/m0-hello");
        let mut out = Vec::new();
        scan_game(&dir).unwrap().write_table(&mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("   101       1  show message"));
        assert!(text.contains("   173       1  erase event"));
        assert!(text.contains(
            "2 file(s) parsed, 0 failed; 14 commands, 3 distinct codes, 0 not yet verified"
        ));
    }
}

//! Makes what a Flatpak test build needs: every crate as a source, as the build
//! has no network, and a manifest that builds the last commit here instead of
//! a release.
//!
//! The list of crates has the same form as `flatpak-cargo-generator.py` in
//! <https://github.com/flatpak/flatpak-builder-tools> gives it.

use crate::{Failure, repository};
use std::fs;
use std::path::Path;
use std::process::Command;

const MANIFEST: &str = "io.github.macg4dave.TillyOS_Games.yml";

/// Tells Cargo to use the crates in the folder that `sources` fills.
const CONFIG: &str = r#"{"type": "inline", "dest": "cargo", "dest-filename": "config.toml", "contents": "[source.vendored-sources]\ndirectory = \"cargo/vendor\"\n\n[source.crates-io]\nreplace-with = \"vendored-sources\"\n"}"#;

pub fn make(folder: &Path) -> Result<(), Failure> {
    fs::create_dir_all(folder)?;
    let lock = fs::read_to_string(repository("Cargo.lock"))?;
    fs::write(folder.join("cargo-sources.json"), sources(&lock)?)?;
    let manifest = fs::read_to_string(repository("flatpak").join(MANIFEST))?;
    fs::write(folder.join(MANIFEST), local(&manifest)?)?;
    let archive = Command::new("git")
        .args(["archive", "--prefix=source/", "-o"])
        .arg(std::path::absolute(folder)?.join("source.tar"))
        .arg("HEAD")
        .current_dir(repository(""))
        .status()?;
    if !archive.success() {
        return Err("git could not pack the last commit".into());
    }
    Ok(())
}

/// Every crate from crates.io in a `Cargo.lock`, as Flatpak sources.
fn sources(lock: &str) -> Result<String, Failure> {
    let mut sources = Vec::new();
    for package in lock.split("[[package]]").skip(1) {
        let field = |key: &str| {
            let mut lines = package.lines();
            lines.find_map(|line| {
                line.strip_prefix(key)?
                    .strip_prefix(" = \"")?
                    .strip_suffix('"')
            })
        };
        let (Some(name), Some(version)) = (field("name"), field("version")) else {
            return Err("a package in Cargo.lock has no name or version".into());
        };
        // Our own crates have no source.
        let Some(source) = field("source") else {
            continue;
        };
        let (true, Some(sum)) = (source.contains("crates.io-index"), field("checksum")) else {
            return Err(format!("{name} does not come from crates.io").into());
        };
        let dest = format!("cargo/vendor/{name}-{version}");
        sources.push(format!(
            r#"{{"type": "archive", "archive-type": "tar-gzip", "url": "https://static.crates.io/crates/{name}/{name}-{version}.crate", "sha256": "{sum}", "dest": "{dest}"}}"#
        ));
        sources.push(format!(
            r#"{{"type": "inline", "dest": "{dest}", "dest-filename": ".cargo-checksum.json", "contents": "{{\"package\": \"{sum}\", \"files\": {{}}}}"}}"#
        ));
    }
    sources.push(CONFIG.to_owned());
    Ok(format!("[\n{}\n]\n", sources.join(",\n")))
}

/// The manifest with the packed last commit in place of the release.
fn local(manifest: &str) -> Result<String, Failure> {
    let release = manifest.split_once("      - type: git\n");
    let (before, after) = release.ok_or("the manifest has no git source")?;
    let rest: String = after
        .split_inclusive('\n')
        .skip_while(|line| line.starts_with("        "))
        .collect();
    Ok(format!(
        "{before}      - type: archive\n        path: source.tar\n{rest}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_borrowed_crate_is_a_source_and_ours_are_not() {
        let lock = fs::read_to_string(repository("Cargo.lock")).unwrap();
        let made = sources(&lock).unwrap();
        let borrowed = lock.matches("\nchecksum = ").count();
        assert_eq!(made.matches("\"type\": \"archive\"").count(), borrowed);
        assert!(made.contains("/crates/macroquad/macroquad-"));
        assert!(!made.contains("tillyos-games"));
    }

    #[test]
    fn a_crate_from_elsewhere_is_refused() {
        let lock = "[[package]]\nname = \"a\"\nversion = \"1.0.0\"\nsource = \"git+https://x\"\n";
        assert!(sources(lock).is_err());
    }

    #[test]
    fn the_test_manifest_builds_this_checkout() {
        let kept = fs::read_to_string(repository("flatpak").join(MANIFEST)).unwrap();
        let made = local(&kept).unwrap();
        assert!(made.contains("path: source.tar"));
        assert!(made.contains("- cargo-sources.json"));
        assert!(!made.contains("type: git") && !made.contains("commit:"));
    }
}

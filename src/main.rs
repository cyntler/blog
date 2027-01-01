mod content;
mod markdown;
mod media;
mod site;

use std::fs;
use std::path::Path;
use std::time::Instant;

use anyhow::{Result, bail, ensure};

const MARKER: &str = ".cyntler-blog";

fn main() -> Result<()> {
    let start = Instant::now();
    let root = Path::new(".");
    let dist = root.join("dist");
    let existing = dist.try_exists()?;
    if existing {
        ensure!(
            !dist.is_symlink()
                && (dist.join(MARKER).is_file() || dist.read_dir()?.next().is_none()),
            "Katalog dist zawiera pliki spoza generatora"
        );
    }

    let staging = tempfile::Builder::new().prefix(".blog-").tempdir_in(root)?;
    let next = staging.path().join("next");
    let previous = staging.path().join("previous");
    let count = site::build(root, &next)?;
    fs::write(next.join(MARKER), "")?;

    // Drop the last good build only after its replacement is in place.
    if existing {
        fs::rename(&dist, &previous)?;
    }
    if let Err(error) = fs::rename(&next, &dist) {
        if existing && fs::rename(&previous, &dist).is_err() {
            let _ = staging.keep();
            bail!(
                "Błąd zapisu dist: {error}. Poprzednia wersja w {}",
                previous.display()
            );
        }
        return Err(error.into());
    }
    println!(
        "Gotowe w {:.2?}. Wpisy: {count}. Wynik w dist/",
        start.elapsed()
    );
    Ok(())
}

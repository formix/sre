//! Where the galaxies live (`docs/DESIGN.md`, "Shared data", "Galaxies").

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

/// The shared directory of an installation.
pub const DEFAULT_DATA_DIR: &str = "/var/games/sre";

/// Overrides the data directory (development, tests).
pub const DATA_DIR_ENV: &str = "SRE_DATA_DIR";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    pub fn new(root: impl Into<PathBuf>) -> DataDir {
        DataDir { root: root.into() }
    }

    /// `$SRE_DATA_DIR`, or `/var/games/sre`.
    pub fn from_env() -> DataDir {
        match std::env::var_os(DATA_DIR_ENV) {
            Some(dir) if !dir.is_empty() => DataDir::new(dir),
            _ => DataDir::new(DEFAULT_DATA_DIR),
        }
    }

    /// True for the installation's shared directory, where only root may
    /// reset galaxies.
    pub fn is_shared(&self) -> bool {
        self.root == Path::new(DEFAULT_DATA_DIR)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn galaxies(&self) -> PathBuf {
        self.root.join("galaxies")
    }

    pub fn database(&self, slug: &str) -> PathBuf {
        self.galaxies().join(format!("{slug}.db"))
    }

    /// The copy made by the daily maintenance.
    pub fn backup(&self, slug: &str) -> PathBuf {
        self.root.join("backup").join(format!("{slug}.db"))
    }

    pub fn lock_file(&self, slug: &str) -> PathBuf {
        self.galaxies().join(format!("{slug}.lock"))
    }

    /// The slugs of the existing galaxies, sorted. An absent directory
    /// holds none.
    pub fn list(&self) -> io::Result<Vec<String>> {
        let entries = match std::fs::read_dir(self.galaxies()) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut slugs = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension() == Some(OsStr::new("db"))
                && let Some(stem) = path.file_stem().and_then(OsStr::to_str)
            {
                slugs.push(stem.to_string());
            }
        }
        slugs.sort();
        Ok(slugs)
    }
}

/// The file name of a galaxy: its name lowercased, each run of characters
/// other than ASCII letters and digits turned into one `-`, none at the
/// ends. Empty for a name of symbols only. The display name is kept as
/// typed in the database.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(c.to_ascii_lowercase());
        } else {
            dash = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_lowercase_with_dashes() {
        assert_eq!(slug("Andromeda"), "andromeda");
        assert_eq!(slug("Large Magellanic Cloud"), "large-magellanic-cloud");
        assert_eq!(slug("Bode's Galaxy"), "bode-s-galaxy");
        assert_eq!(slug(" Sombrero "), "sombrero");
        assert_eq!(slug("NGC  1300 (barred)"), "ngc-1300-barred");
        assert_eq!(slug("Étoile"), "toile");
        assert_eq!(slug("***"), "");
    }

    #[test]
    fn paths_sit_under_galaxies() {
        let dir = DataDir::new("/tmp/sre-test");
        assert_eq!(
            dir.database("andromeda"),
            Path::new("/tmp/sre-test/galaxies/andromeda.db")
        );
        assert_eq!(
            dir.lock_file("andromeda"),
            Path::new("/tmp/sre-test/galaxies/andromeda.lock")
        );
        assert!(!dir.is_shared());
        assert!(DataDir::new(DEFAULT_DATA_DIR).is_shared());
    }

    #[test]
    fn lists_the_galaxy_databases() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = DataDir::new(tmp.path());
        assert!(dir.list().unwrap().is_empty());
        std::fs::create_dir_all(dir.galaxies()).unwrap();
        for file in ["sombrero.db", "andromeda.db", "andromeda.lock", "notes.txt"] {
            std::fs::write(dir.galaxies().join(file), "").unwrap();
        }
        assert_eq!(dir.list().unwrap(), ["andromeda", "sombrero"]);
    }
}

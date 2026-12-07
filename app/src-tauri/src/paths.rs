use std::fs;
use std::path::{Path, PathBuf};

use crate::error::AppResult;

/// Runtime data locations under the app data root (`%APPDATA%\com.fpons.brewaria`).
#[derive(Debug, Clone)]
pub struct DataPaths {
    pub root: PathBuf,
    pub database: PathBuf,
    pub photos: PathBuf,
    pub backups: PathBuf,
}

impl DataPaths {
    /// Resolves the data layout under `root` and creates any missing directory.
    pub fn ensure(root: &Path) -> AppResult<Self> {
        let paths = Self {
            root: root.to_path_buf(),
            database: root.join("brewaria.db"),
            photos: root.join("photos"),
            backups: root.join("backups"),
        };
        fs::create_dir_all(&paths.photos)?;
        fs::create_dir_all(&paths.backups)?;
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_photos_and_backups_directories() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("com.fpons.brewaria");

        let paths = DataPaths::ensure(&root).unwrap();

        assert!(paths.photos.is_dir());
        assert!(paths.backups.is_dir());
        assert_eq!(paths.database, root.join("brewaria.db"));
    }

    #[test]
    fn is_idempotent_when_directories_exist() {
        let dir = tempfile::tempdir().unwrap();
        DataPaths::ensure(dir.path()).unwrap();
        assert!(DataPaths::ensure(dir.path()).is_ok());
    }
}

//! The daily rollup a removed lab (Dictation stats) kept beside History: only
//! counts per day, never text. Hex EU+ no longer writes or reads it, but Clear
//! all history still deletes a file it left behind.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "usage.json";

/// The rollup file beside the history store.
pub fn path(history: &Path) -> PathBuf {
    history.with_file_name(FILE_NAME)
}

/// Deletes the rollup with Clear all history. A missing file is already
/// clear; a failure is logged and left for the next Clear.
pub fn clear(path: &Path) {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "could not clear the usage rollup");
        }
    }
}

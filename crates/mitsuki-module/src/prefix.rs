//! Folders and files a module puts in the game's prefix.

use serde::{Deserialize, Serialize};

use crate::plan::TextFile;

/// What a game needs in its prefix before it starts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrefixChanges {
    /// Changes inside the Windows user folder.
    /// Its name depends on the runner so never spell it out through [`drive_c`](Self::drive_c).
    #[serde(default)]
    pub user_folder: FolderChanges,
    /// Changes inside the `C:` drive.
    #[serde(default)]
    pub drive_c: FolderChanges,
}

/// Every path is relative to the folder being changed and uses `/`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderChanges {
    /// Folders created together with their parents.
    /// A folder that already exists keeps its content.
    #[serde(default)]
    pub folders: Vec<String>,
    /// Small text files written after the folders.
    /// They replace the files already there.
    #[serde(default)]
    pub writes: Vec<TextFile>,
}

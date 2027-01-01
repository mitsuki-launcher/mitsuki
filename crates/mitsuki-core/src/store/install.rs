use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use super::{Dlc, epic, gog, nile};
use crate::library::SourceKind;

#[derive(Debug, Clone, Default)]
pub struct InstallSize {
    pub download_bytes: u64,
    pub install_bytes: u64,
    pub launch_exe: String,
    pub dlcs: Vec<Dlc>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExistingInstall {
    pub bytes: u64,
    pub has_resume: bool,
}

pub async fn fetch_size(kind: SourceKind, app_id: &str) -> Result<InstallSize> {
    match kind {
        SourceKind::Epic => epic::fetch_install_size(app_id).await,
        SourceKind::Gog => gog::fetch_install_size(app_id).await,
        SourceKind::Nile => nile::fetch_install_size(app_id).await,
        kind => anyhow::bail!("{} games have no store install size", kind.as_str()),
    }
}

pub async fn fetch_details(kind: SourceKind, app_id: &str) -> Result<String> {
    match kind {
        SourceKind::Epic => epic::fetch_game_details(app_id).await,
        SourceKind::Gog => gog::fetch_game_details(app_id).await,
        kind => anyhow::bail!("{} games have no store details", kind.as_str()),
    }
}

pub fn inspect_existing(kind: SourceKind, app_id: &str, dir: &Path) -> ExistingInstall {
    if app_id.is_empty() || dir.as_os_str().is_empty() {
        return ExistingInstall::default();
    }
    let (bytes, has_resume) = match kind {
        SourceKind::Epic => epic::inspect_existing_install(app_id, dir),
        SourceKind::Gog => gog::inspect_existing_install(app_id, dir),
        SourceKind::Nile => nile::inspect_existing_install(app_id, dir),
        _ => return ExistingInstall::default(),
    };
    ExistingInstall { bytes, has_resume }
}

pub fn dir_has_game(kind: SourceKind, app_id: &str, launch_exe: &str, dir: &Path) -> bool {
    if dir.as_os_str().is_empty() {
        return false;
    }
    match kind {
        SourceKind::Epic if launch_exe.is_empty() => dir.join(".egstore").exists(),
        SourceKind::Epic => dir.join(launch_exe).exists(),
        SourceKind::Gog => !app_id.is_empty() && gog::source::dir_has_info_marker(dir, app_id),
        SourceKind::Nile => nile::fuel::path_in(dir).exists(),
        _ => false,
    }
}

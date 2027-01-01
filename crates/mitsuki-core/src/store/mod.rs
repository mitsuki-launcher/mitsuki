pub mod account;
pub mod cache;
pub mod cloud_saves;
pub mod dlc;
pub mod epic;
pub mod game;
pub mod gog;
pub mod install;
pub mod nile;
pub mod playtime;
pub mod registry;
mod setup_marker;
pub mod size_text;
pub mod steam;

use crate::desktop;
use crate::downloads;
use crate::library::{Game, LaunchConfig, SourceKind};
use anyhow::{Result, anyhow};

pub use dlc::Dlc;
pub use game::{CardState, StoreGame};

pub struct UpdateInfo {
    pub from_version: String,
    pub to_version: String,
}

pub fn full_banner(source: &str, app_id: &str) -> Option<String> {
    match source {
        "epic" => epic::full_banner(app_id),
        "gog" => cached_banner(gog::load_cached_library(), app_id),
        "nile" => cached_banner(nile::load_cached_library(), app_id),
        _ => None,
    }
}

fn cached_banner(games: Vec<StoreGame>, app_id: &str) -> Option<String> {
    games.into_iter().find(|g| g.app_name == app_id).and_then(|g| g.banner)
}

fn login_code<'a>(pasted: &'a str, param: &str) -> &'a str {
    let pasted = pasted.trim();
    pasted
        .split(['?', '&', '#'])
        .find_map(|part| part.strip_prefix(param)?.strip_prefix('='))
        .unwrap_or(pasted)
}

pub fn library_game(kind: SourceKind, app_id: &str, name: &str) -> Result<Game> {
    let (info, category) = match kind {
        SourceKind::Epic => (epic::find_installed_info(app_id), "Epic Games"),
        SourceKind::Gog => (gog::find_installed_info(app_id), "GOG"),
        SourceKind::Nile => (nile::find_installed_info(app_id), "Amazon"),
        kind => anyhow::bail!("{} games have no install info", kind.as_str()),
    };
    let info = info.ok_or_else(|| anyhow!("no install info for {app_id}"))?;
    let launch = match kind {
        SourceKind::Gog => LaunchConfig {
            args: gog::source::primary_args(&info.install_path, app_id),
            ..LaunchConfig::default()
        },
        SourceKind::Nile => nile::fuel::load(&info.install_path)?.launch_config(&info.install_path),
        _ => LaunchConfig::default(),
    };
    let fallback = if name.is_empty() { app_id } else { name };
    let title = info.title.unwrap_or_else(|| fallback.to_string());

    let mut game = Game::from_store(kind, app_id, title, info.executable);
    game.metadata.categories = vec![category.to_string()];
    game.launch = launch;
    Ok(game)
}

pub fn uninstall(game: &Game) -> Result<()> {
    let app_id = &game.source.app_id;
    if app_id.is_empty() {
        anyhow::bail!("'{}' has no store app id", game.metadata.name);
    }
    downloads::manager().cancel_app(app_id);
    match game.source.kind {
        SourceKind::Epic => epic::uninstall(app_id)?,
        SourceKind::Gog => gog::uninstall(app_id, &game.metadata.name)?,
        SourceKind::Nile => nile::uninstall(app_id)?,
        kind => anyhow::bail!("{} games have no store uninstall", kind.as_str()),
    }
    if let Err(e) = desktop::delete_game(game) {
        tracing::error!("failed to remove game file: {}", e);
    }
    Ok(())
}

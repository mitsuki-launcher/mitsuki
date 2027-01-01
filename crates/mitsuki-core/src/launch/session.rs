use anyhow::{Error, Result};

use super::{SaveConflict, error_text, precheck_exe, start};
use crate::i18n::Phrase;
use crate::library::Game;
use crate::process::{self, ErrorAction, ErrorNotification};
use crate::{notifications, runners};

pub fn claim(game: &Game) -> bool {
    let id = game.id();
    if !process::is_launching(id) && !process::launch_blocked(id) {
        process::mark_launching(id);
        return true;
    }

    tracing::warn!("game '{}' is already running or launching", game.metadata.name);
    process::notify_error(ErrorNotification {
        game_id: id.to_string(),
        title: Phrase::LaunchFailed.into(),
        message: Phrase::GameBusy.into(),
        action: ErrorAction::None,
    });
    false
}

pub fn check_ready(game: &Game) -> Result<()> {
    precheck_exe(game)?;
    if runners::is_latest_updating(&game.wine.version) {
        anyhow::bail!(Phrase::RunnerUpdating.with([&game.wine.version]));
    }
    Ok(())
}

pub fn spawn(game: Game) {
    let name = game.metadata.name.clone();
    if game.runner.runner_type.is_steam() {
        notifications::info(name.clone(), Phrase::SteamLaunch);
    }
    std::thread::spawn(move || match start(&game) {
        Ok(proc_id) => {
            process::clear_launching(game.id());
            tracing::info!("game '{name}' launched, process id: {proc_id:?}");
            tracing::debug!("logs: {}", crate::logs_dir().display());
        }
        Err(e) => report_failure(&game, &e),
    });
}

pub fn report_failure(game: &Game, e: &Error) {
    tracing::error!("failed to launch '{}': {e:#}", game.metadata.name);
    process::notify_game_exited(game.id());
    if let Some(conflict) = e.downcast_ref::<SaveConflict>() {
        process::notify_save_conflict(conflict.clone());
        return;
    }
    process::notify_error(ErrorNotification {
        game_id: game.id().to_string(),
        title: Phrase::LaunchFailed.into(),
        message: error_text(e),
        action: ErrorAction::for_launch_error(e),
    });
}

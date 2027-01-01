use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use mitsuki_core::library::{Game, SourceKind};
use mitsuki_core::media::{self, MediaSlot};
use mitsuki_core::{anyhow, store};

impl super::qobject::GameModel {
    pub(super) fn register_store_game(
        self: Pin<&mut Self>,
        kind: SourceKind,
        app_id: &QString,
        display_name: &QString,
        prefix_path: &QString,
        runner_version: &QString,
        dlcs: &QString,
    ) -> QString {
        let app_id = app_id.to_string();
        if self.library.game(&app_id).is_some() {
            tracing::info!("already in library: {app_id}");
            return QString::from(&app_id);
        }

        let mut game = match store::library_game(kind, &app_id, &display_name.to_string()) {
            Ok(game) => game
                .with_prefix(prefix_path.to_string())
                .with_runner_version(runner_version.to_string()),
            Err(e) => {
                tracing::warn!("leaving library alone: {e:#}");
                return QString::default();
            }
        };
        game.source.dlcs = serde_json::from_str(&dlcs.to_string()).unwrap_or_default();
        self.register_game(game)
    }

    pub(super) fn register_game(self: Pin<&mut Self>, game: Game) -> QString {
        self.add_registered(game.register())
    }

    pub(super) fn add_registered(mut self: Pin<&mut Self>, registered: anyhow::Result<Game>) -> QString {
        let game = match registered {
            Ok(game) => game,
            Err(e) => {
                tracing::error!("failed to save game: {e:#}");
                return QString::default();
            }
        };
        let id = QString::from(game.id());
        tracing::info!("added '{}' as id '{id}'", game.metadata.name);
        self.as_mut().fetch_media(MediaSlot::Live, game.clone());
        self.add_game(game);
        id
    }

    pub(super) fn fetch_media(self: Pin<&mut Self>, slot: MediaSlot, game: Game) {
        let on_asset = super::media_changed_notifier(self.qt_thread(), game.id().to_string());
        std::thread::spawn(move || media::fetch_for_game(slot, &game, on_asset));
    }
}

use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use mitsuki_core::i18n::{Phrase, Text};
use mitsuki_core::store::epic;
use mitsuki_core::{launch, notifications};

impl super::qobject::GameModel {
    fn is_epic_game(&self, id: &str) -> bool {
        match self.library.game(id) {
            Some(game) if game.is_epic() => true,
            Some(_) => {
                tracing::warn!("game '{}' is not epic", id);
                false
            }
            None => {
                tracing::warn!("game '{}' not found", id);
                false
            }
        }
    }

    pub fn epic_toggle_overlay(mut self: Pin<&mut Self>, game_id: &QString, enable: bool) -> bool {
        let id = game_id.to_string();
        if !self.is_epic_game(&id) {
            return false;
        }
        let Some(game) = self.as_mut().update_game(&id, |g| g.source.eos_overlay = enable) else {
            return false;
        };
        let game_name = game.metadata.name.clone();
        let prefix = launch::resolve_prefix(&game);

        let qt_thread = self.as_mut().qt_thread();
        std::thread::spawn(move || {
            use mitsuki_core::store::epic::eos_overlay;

            let title = Text::from("EOS Overlay".to_string());
            let (starting, done, failed) = if enable {
                (Phrase::OverlayEnabling, Phrase::OverlayEnabled, Phrase::OverlayEnableFailed)
            } else {
                (Phrase::OverlayDisabling, Phrase::OverlayDisabled, Phrase::OverlayDisableFailed)
            };
            notifications::info(title.clone(), starting.with([&game_name]));

            let result = if enable { eos_overlay::enable(&prefix) } else { eos_overlay::disable(&prefix) };

            match result {
                Ok(_) => {
                    notifications::success(title, done.with([&game_name]));
                }
                Err(e) => {
                    notifications::error(title, failed.with([e]));
                    // roll back the persisted flag so the ui toggle re-syncs to the real state
                    let _ = qt_thread.queue(move |obj: Pin<&mut super::qobject::GameModel>| {
                        obj.update_game(&id, |g| g.source.eos_overlay = !enable);
                    });
                }
            }
        });

        true
    }

    pub fn epic_overlay_is_installed(&self) -> bool {
        epic::eos_overlay::is_installed()
    }
}

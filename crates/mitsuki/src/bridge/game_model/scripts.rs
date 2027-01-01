use std::pin::Pin;

use cxx_qt_lib::QString;

use mitsuki_core::library::Game;

impl super::qobject::GameModel {
    pub fn register_game_json(self: Pin<&mut Self>, game_json: &QString) -> QString {
        match serde_json::from_str::<Game>(&game_json.to_string()) {
            Ok(game) => self.register_game(game),
            Err(e) => {
                tracing::error!("register_game_json: invalid game json: {e}");
                QString::default()
            }
        }
    }
}

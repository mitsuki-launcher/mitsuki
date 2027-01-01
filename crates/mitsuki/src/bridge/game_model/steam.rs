use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use mitsuki_core::settings;
use mitsuki_core::store::steam;

use crate::bridge::path_qstring;

impl super::qobject::GameModel {
    pub fn steam_local_library_image(&self, appid: &QString) -> QString {
        let appid_str = appid.to_string();
        match steam::local::find_local_library_image(&appid_str) {
            Some(path) => path_qstring(&path),
            None => QString::default(),
        }
    }

    pub fn steam_import_game(self: Pin<&mut Self>, appid: &QString, name: &QString) -> bool {
        let appid = appid.to_string();
        if self.library.game(&appid).is_some() {
            tracing::info!("already in library: {appid}");
            return true;
        }
        let game = steam::library_game(&appid, &name.to_string());
        !self.register_game(game).is_empty()
    }

    pub fn has_steam_api_key(&self) -> bool {
        !settings::get().steam.api_key.is_empty()
    }

    pub fn steam_sync_playtime(mut self: Pin<&mut Self>) {
        let api_key = settings::get().steam.api_key.clone();
        if api_key.is_empty() {
            return;
        }

        tracing::info!("syncing playtime from steam api...");
        let qt_thread = self.as_mut().qt_thread();

        // blocking reqwest inside #[tokio::main] panics; escape to an os thread, then marshal the mutation back via qt_thread.queue
        std::thread::spawn(move || {
            let fetch_result = steam::fetch_playtime_data(&api_key);

            let _ = qt_thread.queue(move |mut obj: Pin<&mut super::qobject::GameModel>| {
                let steam_data = match fetch_result {
                    Ok(d) => d,
                    Err(e) => {
                        tracing::error!("steam sync failed: {}", e);
                        return;
                    }
                };

                let steam_ids: Vec<String> = obj
                    .library
                    .game
                    .iter()
                    .filter(|g| g.runner.runner_type.is_steam())
                    .map(|g| g.metadata.id.clone())
                    .collect();

                let mut updated = 0;
                for id in &steam_ids {
                    if let Some(&entry) = steam_data.get(id) {
                        obj.as_mut().update_game(id, |g| steam::apply_playtime(g, entry));
                        updated += 1;
                    }
                }
                tracing::info!("updated {}/{} steam games", updated, steam_ids.len());
            });
        });
    }
}

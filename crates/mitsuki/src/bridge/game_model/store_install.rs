use std::path::Path;
use std::pin::Pin;

use cxx_qt_lib::QString;

use mitsuki_core::install_sizes;
use mitsuki_core::library::SourceKind;
use mitsuki_core::store::{install, playtime};

use crate::bridge::expand_path;

fn kind_of(store: &QString) -> SourceKind {
    store.to_string().parse().unwrap_or_default()
}

impl super::qobject::GameModel {
    pub fn store_check_existing_install(&self, store: &QString, app_id: &QString, install_path: &QString) -> QString {
        let path = expand_path(install_path);
        let existing = install::inspect_existing(kind_of(store), &app_id.to_string(), Path::new(path.trim()));
        QString::from(&serde_json::to_string(&existing).unwrap_or_default())
    }

    pub fn store_dir_has_game(
        &self,
        store: &QString,
        app_id: &QString,
        launch_exe: &QString,
        install_path: &QString,
    ) -> bool {
        let path = expand_path(install_path);
        install::dir_has_game(kind_of(store), &app_id.to_string(), &launch_exe.to_string(), Path::new(path.trim()))
    }

    pub fn fetch_store_install_size(self: Pin<&mut Self>, request_id: &QString, store: &QString, app_id: &QString) {
        let kind = kind_of(store);
        let app_id = app_id.to_string();

        install_sizes::spawn_fetch_ex(request_id.to_string(), move || async move {
            install::fetch_size(kind, &app_id)
                .await
                .map(|s| {
                    let dlcs = serde_json::to_string(&s.dlcs).unwrap_or_else(|_| "[]".to_string());
                    (s.download_bytes, s.install_bytes, s.launch_exe, dlcs)
                })
                .map_err(|e| e.to_string())
        });
    }

    pub fn fetch_store_game_details(self: Pin<&mut Self>, request_id: &QString, store: &QString, app_id: &QString) {
        let kind = kind_of(store);
        let app_id = app_id.to_string();

        install_sizes::spawn_fetch_details(request_id.to_string(), move || async move {
            install::fetch_details(kind, &app_id).await.map_err(|e| e.to_string())
        });
    }

    pub fn store_import_after_install(
        mut self: Pin<&mut Self>,
        store: &QString,
        app_id: &QString,
        display_name: &QString,
        prefix_path: &QString,
        runner_version: &QString,
        dlcs: &QString,
    ) -> QString {
        let kind = kind_of(store);
        let id = self
            .as_mut()
            .register_store_game(kind, app_id, display_name, prefix_path, runner_version, dlcs);
        if !id.is_empty() && playtime::is_synced(kind) {
            self.sync_playtime();
        }
        id
    }
}

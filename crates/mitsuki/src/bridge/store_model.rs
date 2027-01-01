#![allow(clippy::too_many_arguments)]

use super::store_rows;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QModelIndex, QString, QVariant};
use mitsuki_core::components;
use mitsuki_core::library::{Library, SourceKind};
use mitsuki_core::store::account::{self, Account};
use mitsuki_core::store::{StoreGame, cache};
use std::collections::HashMap;
use std::pin::Pin;
use tokio::sync::Mutex;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QVariant = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        #[qproperty(QString, store, READ, WRITE = set_store, NOTIFY)]
        #[qproperty(bool, is_logged_in, cxx_name = "isLoggedIn")]
        #[qproperty(bool, is_refreshing, cxx_name = "isRefreshing")]
        #[qproperty(QString, display_name, cxx_name = "displayName")]
        #[qproperty(QString, login_url, cxx_name = "loginUrl")]
        #[qproperty(bool, tool_ready, cxx_name = "toolReady")]
        #[qproperty(bool, tool_installing, cxx_name = "toolInstalling")]
        type StoreModel = super::StoreModelRust;
    }

    unsafe extern "RustQt" {
        #[cxx_name = "rowCount"]
        #[cxx_override]
        fn row_count(self: &StoreModel, parent: &QModelIndex) -> i32;

        #[cxx_override]
        fn data(self: &StoreModel, index: &QModelIndex, role: i32) -> QVariant;

        #[cxx_name = "roleNames"]
        #[cxx_override]
        fn role_names(self: &StoreModel) -> QHash_i32_QByteArray;

        fn set_store(self: Pin<&mut StoreModel>, store: QString);

        #[qinvokable]
        fn login(self: Pin<&mut StoreModel>, code: &QString);

        #[qinvokable]
        fn logout(self: Pin<&mut StoreModel>);

        #[qinvokable]
        fn refresh(self: Pin<&mut StoreModel>);

        #[qinvokable]
        fn enqueue_install(
            self: Pin<&mut StoreModel>,
            index: i32,
            install_path: &QString,
            prefix_path: &QString,
            runner_version: &QString,
            is_import: bool,
            import_existing: bool,
            dlcs: &QString,
        ) -> QString;

        #[qinvokable]
        fn get_game_at(self: &StoreModel, index: i32) -> QMap_QString_QVariant;

        #[qinvokable]
        fn install_tools(self: Pin<&mut StoreModel>);

        #[qinvokable]
        fn refresh_tools(self: Pin<&mut StoreModel>);
    }

    unsafe extern "RustQt" {
        #[cxx_name = "beginResetModel"]
        #[inherit]
        fn begin_reset_model(self: Pin<&mut StoreModel>);

        #[cxx_name = "endResetModel"]
        #[inherit]
        fn end_reset_model(self: Pin<&mut StoreModel>);
    }

    impl cxx_qt::Threading for StoreModel {}
}

#[derive(Default)]
pub struct StoreModelRust {
    pub store: QString,
    pub kind: SourceKind,
    pub games: Vec<StoreGame>,
    // app_name -> library game id, drives the three-state card ui and attributes downloads
    pub library_ids: HashMap<String, String>,
    pub is_logged_in: bool,
    pub is_refreshing: bool,
    pub display_name: QString,
    pub login_url: QString,
    pub login_fetching: bool,
    pub tool_ready: bool,
    pub tool_installing: bool,
}

impl qobject::StoreModel {
    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.rust().games.len() as i32
    }

    pub fn role_names(&self) -> qobject::QHash_i32_QByteArray {
        store_rows::role_names()
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        store_rows::role_data(&self.rust().games, &self.rust().library_ids, index.row(), role)
    }

    pub fn set_store(mut self: Pin<&mut Self>, store: QString) {
        if self.store == store {
            return;
        }
        let kind = store.to_string().parse().unwrap_or_default();
        let rust = self.as_mut().rust_mut().get_mut();
        rust.store = store;
        rust.kind = kind;
        self.as_mut().store_changed();

        // blocking_lock would panic inside the tokio runtime; try_lock is safe at startup
        if let Some(Ok(account)) = Account::of(kind).map(Mutex::try_lock) {
            self.as_mut().set_is_logged_in(account.is_logged_in());
            self.as_mut().set_display_name(QString::from(account.display_name()));
            self.as_mut().set_login_url(QString::from(&account.login_url()));
        }
        self.set_tool_ready(components::ready(&account::tools(kind)));
    }

    fn account(&self) -> Option<&'static Mutex<Account>> {
        let account = Account::of(self.kind);
        if account.is_none() {
            tracing::error!("'{}' is not a store with an account", self.store);
        }
        account
    }

    fn set_games(mut self: Pin<&mut Self>, games: Vec<StoreGame>, library_ids: HashMap<String, String>) {
        self.as_mut().begin_reset_model();
        let rust = self.as_mut().rust_mut().get_mut();
        rust.games = games;
        rust.library_ids = library_ids;
        self.end_reset_model();
    }

    pub fn install_tools(mut self: Pin<&mut Self>) {
        if self.tool_installing {
            return;
        }
        self.as_mut().set_tool_installing(true);
        let kind = self.kind;
        let qt_thread = self.qt_thread();
        tokio::spawn(async move {
            let ok = components::ensure(&account::tools(kind))
                .await
                .map_err(|e| tracing::error!("{} tools install failed: {e}", kind.as_str()))
                .is_ok();
            let _ = qt_thread.queue(move |mut obj: Pin<&mut qobject::StoreModel>| {
                obj.as_mut().set_tool_installing(false);
                obj.as_mut().set_tool_ready(ok);
                if ok {
                    obj.begin_login();
                }
            });
        });
    }

    pub fn refresh_tools(mut self: Pin<&mut Self>) {
        let ready = components::ready(&account::tools(self.kind));
        self.as_mut().set_tool_ready(ready);
        if ready {
            self.begin_login();
        }
    }

    fn begin_login(mut self: Pin<&mut Self>) {
        if self.is_logged_in || self.login_fetching || !self.login_url.is_empty() {
            return;
        }
        let Some(account) = self.account() else {
            return;
        };
        self.as_mut().rust_mut().get_mut().login_fetching = true;
        let qt_thread = self.qt_thread();

        tokio::spawn(async move {
            let url = account
                .lock()
                .await
                .begin_login()
                .await
                .inspect_err(|e| tracing::error!("begin_login failed: {e}"))
                .unwrap_or_default();
            let _ = qt_thread.queue(move |mut obj: Pin<&mut qobject::StoreModel>| {
                obj.as_mut().set_login_url(QString::from(&url));
                obj.rust_mut().get_mut().login_fetching = false;
            });
        });
    }

    pub fn login(self: Pin<&mut Self>, code: &QString) {
        let Some(account) = self.account() else {
            return;
        };
        let code = code.to_string();
        let qt_thread = self.qt_thread();

        tokio::spawn(async move {
            let mut account = account.lock().await;
            let name = match account.login(&code).await {
                Ok(name) => name,
                Err(e) => {
                    tracing::error!("login failed: {e}");
                    return;
                }
            };
            let url = account.login_url();
            let _ = qt_thread.queue(move |mut obj: Pin<&mut qobject::StoreModel>| {
                obj.as_mut().set_is_logged_in(true);
                obj.as_mut().set_display_name(QString::from(&name));
                obj.as_mut().set_login_url(QString::from(&url));
                obj.refresh();
            });
        });
    }

    pub fn logout(self: Pin<&mut Self>) {
        let Some(account) = self.account() else {
            return;
        };
        let qt_thread = self.qt_thread();

        tokio::spawn(async move {
            let mut account = account.lock().await;
            if let Err(e) = account.logout().await {
                tracing::error!("logout failed: {e}");
            }
            let url = account.login_url();
            let _ = qt_thread.queue(move |mut obj: Pin<&mut qobject::StoreModel>| {
                obj.as_mut().set_is_logged_in(false);
                obj.as_mut().set_display_name(QString::default());
                obj.as_mut().set_login_url(QString::from(&url));
                obj.as_mut().set_games(Vec::new(), HashMap::new());
                obj.refresh_tools();
            });
        });
    }

    pub fn refresh(mut self: Pin<&mut Self>) {
        if self.is_refreshing {
            return;
        }
        let Some(account) = self.account() else {
            return;
        };
        self.as_mut().set_is_refreshing(true);
        let kind = self.kind;
        let qt_thread = self.qt_thread();

        tokio::spawn(async move {
            let (cached, ids) = tokio::task::spawn_blocking(move || {
                (cache::load_library(kind.as_str()), Library::game_ids_by_app_id(kind))
            })
            .await
            .unwrap_or_default();

            if !cached.is_empty() {
                let _ = qt_thread.queue(move |obj: Pin<&mut qobject::StoreModel>| {
                    if obj.games.is_empty() {
                        obj.set_games(cached, ids);
                    }
                });
            }

            let result = account.lock().await.list_games().await;
            let games = match result {
                Ok(games) => games,
                Err(e) => {
                    tracing::error!("refresh failed: {e}");
                    let _ = qt_thread.queue(|obj: Pin<&mut qobject::StoreModel>| {
                        obj.set_is_refreshing(false);
                    });
                    return;
                }
            };
            let ids = tokio::task::spawn_blocking(move || Library::game_ids_by_app_id(kind))
                .await
                .unwrap_or_default();
            let _ = qt_thread.queue(move |mut obj: Pin<&mut qobject::StoreModel>| {
                if obj.games != games || obj.library_ids != ids {
                    obj.as_mut().set_games(games, ids);
                }
                obj.set_is_refreshing(false);
            });
        });
    }

    pub fn enqueue_install(
        self: Pin<&mut Self>,
        index: i32,
        install_path: &QString,
        prefix_path: &QString,
        runner_version: &QString,
        is_import: bool,
        import_existing: bool,
        dlcs: &QString,
    ) -> QString {
        let Some(game) = usize::try_from(index).ok().and_then(|i| self.games.get(i)) else {
            tracing::error!("enqueue_install: bad index {index}");
            return QString::default();
        };

        store_rows::enqueue_install(
            self.kind.as_str(),
            game,
            &store_rows::InstallOptions {
                install_path,
                prefix_path,
                runner_version,
                is_import,
                import_existing,
                dlcs,
                game_id: self.library_ids.get(&game.app_name).map_or("", String::as_str),
            },
        )
    }

    pub fn get_game_at(&self, index: i32) -> cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant> {
        store_rows::game_map(&self.rust().games, &self.rust().library_ids, index)
    }
}

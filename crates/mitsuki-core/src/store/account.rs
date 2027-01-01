use std::sync::LazyLock;

use anyhow::Result;
use tokio::sync::Mutex;

use super::StoreGame;
use super::epic::EpicStore;
use super::gog::GogStore;
use super::nile::NileStore;
use crate::components::{self, ComponentSpec};
use crate::library::SourceKind;

static EPIC: LazyLock<Mutex<Account>> = LazyLock::new(|| Mutex::new(Account::Epic(EpicStore::new())));
static GOG: LazyLock<Mutex<Account>> = LazyLock::new(|| Mutex::new(Account::Gog(GogStore::new())));
static NILE: LazyLock<Mutex<Account>> = LazyLock::new(|| Mutex::new(Account::Nile(NileStore::new())));

pub enum Account {
    Epic(EpicStore),
    Gog(GogStore),
    Nile(NileStore),
}

impl Account {
    pub fn of(kind: SourceKind) -> Option<&'static Mutex<Self>> {
        match kind {
            SourceKind::Epic => Some(&EPIC),
            SourceKind::Gog => Some(&GOG),
            SourceKind::Nile => Some(&NILE),
            _ => None,
        }
    }

    pub fn is_logged_in(&self) -> bool {
        match self {
            Self::Epic(store) => store.is_logged_in(),
            Self::Gog(store) => store.is_logged_in(),
            Self::Nile(store) => store.is_logged_in(),
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Epic(store) => &store.display_name,
            Self::Gog(store) => &store.display_name,
            Self::Nile(store) => &store.display_name,
        }
    }

    // empty when the store only hands one out through begin_login
    pub fn login_url(&self) -> String {
        match self {
            Self::Epic(_) => EpicStore::get_login_url(),
            Self::Gog(_) => GogStore::get_login_url(),
            Self::Nile(_) => String::new(),
        }
    }

    pub async fn begin_login(&mut self) -> Result<String> {
        match self {
            Self::Nile(store) => store.begin_login().await,
            _ => Ok(self.login_url()),
        }
    }

    pub async fn login(&mut self, code: &str) -> Result<String> {
        match self {
            Self::Epic(store) => store.login(code).await,
            Self::Gog(store) => store.login(code).await,
            Self::Nile(store) => store.login(code).await,
        }
    }

    pub async fn logout(&mut self) -> Result<()> {
        match self {
            Self::Epic(store) => store.logout().await,
            Self::Gog(store) => {
                store.logout();
                Ok(())
            }
            Self::Nile(store) => store.logout().await,
        }
    }

    pub async fn list_games(&mut self) -> Result<Vec<StoreGame>> {
        match self {
            Self::Epic(store) => store.list_games().await,
            Self::Gog(store) => store.list_games().await,
            Self::Nile(store) => store.list_games().await,
        }
    }
}

pub fn tools(kind: SourceKind) -> Vec<&'static ComponentSpec> {
    match kind {
        SourceKind::Epic => components::epic_tools(),
        SourceKind::Gog => components::gog_tools(),
        SourceKind::Nile => components::nile_tools(),
        _ => Vec::new(),
    }
}

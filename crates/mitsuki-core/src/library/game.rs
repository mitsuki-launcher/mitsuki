use super::config::{
    GraphicsConfig, LaunchConfig, RunnerConfig, RunnerType, SourceConfig, SourceKind, SystemConfig, WineConfig,
};
use super::storage::Library;
use crate::defaults::{CopyMode, Defaults, FIELDS};
use crate::media::slugify;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Game {
    #[serde(flatten)]
    pub metadata: Metadata,
    #[serde(default)]
    pub runner: RunnerConfig,
    #[serde(default)]
    pub wine: WineConfig,
    #[serde(default)]
    pub launch: LaunchConfig,
    #[serde(default)]
    pub graphics: GraphicsConfig,
    #[serde(default)]
    pub system: SystemConfig,
    // kept at the bottom so users arent tempted to touch it. touching this = boom
    #[serde(default)]
    pub source: SourceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metadata {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub sort_name: String,
    #[serde(default)]
    pub slug: String,
    pub exe: PathBuf,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub playtime: f64,
    #[serde(default)]
    pub last_played: String,
    #[serde(default)]
    pub added: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_pos: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merged_into: Option<String>,
    #[serde(default)]
    pub banner: String,
    #[serde(default)]
    pub coverart: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub showcase_background: String,
    #[serde(default)]
    pub favourite: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default, skip_serializing_if = "ShowcaseFrame::is_default")]
    pub showcase_frame: ShowcaseFrame,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ShowcaseFrame {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for ShowcaseFrame {
    fn default() -> Self {
        Self { x: 0.5, y: 0.5, zoom: 1.0 }
    }
}

impl ShowcaseFrame {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn default_color() -> String {
    "#1a1a2e".to_string()
}

pub(super) fn rfc3339_of(t: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn rfc3339_now() -> String {
    rfc3339_of(SystemTime::now())
}

impl Metadata {
    pub fn new(id: String, name: String, exe: PathBuf) -> Self {
        Self {
            id,
            name,
            sort_name: String::new(),
            slug: String::new(),
            exe,
            color: default_color(),
            playtime: 0.0,
            last_played: String::new(),
            added: rfc3339_now(),
            custom_pos: None,
            merged_into: None,
            banner: String::new(),
            coverart: String::new(),
            icon: String::new(),
            showcase_background: String::new(),
            favourite: false,
            hidden: false,
            categories: Vec::new(),
            showcase_frame: ShowcaseFrame::default(),
        }
    }

    pub fn slug(&self) -> String {
        if self.slug.trim().is_empty() { slugify(&self.name) } else { self.slug.clone() }
    }
}

// names built as slug_id (old shortcut targets, log folders) carry the id after the last underscore
pub fn id_from_slug_id(name: &str) -> &str {
    name.rsplit_once('_').map_or(name, |(_, id)| id)
}

pub fn generate_id() -> String {
    let mut hash = RandomState::new().hash_one(SystemTime::now());
    let chars: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let base = chars.len() as u64;
    (0..6)
        .map(|_| {
            let c = chars[(hash % base) as usize];
            hash /= base;
            c as char
        })
        .collect()
}

impl Game {
    pub fn new(name: String, exe: PathBuf) -> Self {
        Self {
            metadata: Metadata::new(generate_id(), name, exe),
            source: SourceConfig::default(),
            runner: RunnerConfig::default(),
            wine: WineConfig::default(),
            launch: LaunchConfig::default(),
            graphics: GraphicsConfig::default(),
            system: SystemConfig::default(),
        }
    }

    pub fn from_store(kind: SourceKind, app_id: &str, name: String, exe: PathBuf) -> Self {
        let mut game = Self::new(name, exe);
        game.metadata.id = app_id.to_string();
        game.source.kind = kind;
        game.source.app_id = app_id.to_string();
        game
    }

    pub fn register(mut self) -> Result<Self> {
        self.seed_from_defaults(&Defaults::load());
        Library::save_game(&self)?;
        Ok(self)
    }

    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.wine.prefix = prefix.into();
        self
    }

    pub fn with_runner(mut self, runner_type: RunnerType) -> Self {
        self.runner.runner_type = runner_type;
        self
    }

    pub fn with_runner_version(mut self, version: impl Into<String>) -> Self {
        self.wine.version = version.into();
        self
    }

    pub fn with_prefix_arch(mut self, arch: impl Into<String>) -> Self {
        self.wine.prefix_arch = arch.into();
        self
    }

    pub fn id(&self) -> &str {
        &self.metadata.id
    }

    pub fn slug(&self) -> String {
        self.metadata.slug()
    }

    pub fn slug_with_id(&self) -> String {
        format!("{}_{}", self.slug(), self.id())
    }

    pub fn added_key(&self) -> (&str, &str) {
        (&self.metadata.added, &self.metadata.id)
    }

    pub fn display_sort_key(&self) -> String {
        let m = &self.metadata;
        let s = if m.sort_name.trim().is_empty() { &m.name } else { &m.sort_name };
        s.trim().to_lowercase()
    }

    // falls back to metadata.id for games imported before the source section existed
    pub fn effective_app_id(&self) -> &str {
        if self.source.app_id.is_empty() { &self.metadata.id } else { &self.source.app_id }
    }

    pub fn is_epic(&self) -> bool {
        self.source.kind == SourceKind::Epic
    }

    pub fn is_gog(&self) -> bool {
        self.source.kind == SourceKind::Gog
    }

    // steam/flatpak/native launch outside wine, so they don't use a mitsuki-managed prefix, damn gaijin...
    pub fn uses_wine_prefix(&self) -> bool {
        self.runner.runner_type == RunnerType::Wine
    }

    pub fn launches_exe(&self) -> bool {
        match self.runner.runner_type {
            RunnerType::Native => true,
            RunnerType::Wine => !self.is_epic(),
            RunnerType::Steam | RunnerType::Flatpak => false,
        }
    }

    // skips fields the caller already set so per-source picks (steam:appid etc) survive
    pub fn seed_from_defaults(&mut self, d: &Defaults) {
        d.apply_to(self, FIELDS.iter().map(|f| f.key), CopyMode::Seed);
    }
}

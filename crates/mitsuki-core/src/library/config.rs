use crate::dll_packs;
use crate::fs_util::is_windows_executable;
use crate::string_enum::string_enum;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SourceKind {
    #[default]
    Manual,
    Epic,
    Steam,
    Gog,
    Nile,
    Gacha,
}

string_enum!(SourceKind {
    Manual => "",
    Epic => "epic",
    Steam => "steam",
    Gog => "gog",
    Nile => "nile",
    Gacha => "gacha",
});

impl SourceKind {
    // the STORE value umu wants, so protonfixes can match the game
    pub fn umu_store(self) -> Option<&'static str> {
        match self {
            Self::Epic => Some("egs"),
            Self::Gog => Some("gog"),
            Self::Nile => Some("amazon"),
            _ => None,
        }
    }

    pub fn store_name(self) -> Option<&'static str> {
        match self {
            Self::Epic => Some("Epic"),
            Self::Steam => Some("Steam"),
            Self::Gog => Some("GOG"),
            Self::Nile => Some("Amazon"),
            Self::Manual | Self::Gacha => None,
        }
    }

    pub fn has_updates(self) -> bool {
        matches!(self, Self::Gacha | Self::Epic | Self::Gog | Self::Nile)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SourceConfig {
    pub kind: SourceKind,
    pub app_id: String,
    pub eos_overlay: bool,
    pub cloud_saves: bool,
    pub save_path: String,
    // store dlc ids the user installed; updates must re-send these or gogdl drops the files apparently? i genuinely dont fully know
    pub dlcs: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub predownload_dismissed: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_playtime: Option<u64>,
    pub comet: bool,
}

impl Default for SourceConfig {
    fn default() -> Self {
        Self {
            kind: SourceKind::default(),
            app_id: String::new(),
            eos_overlay: false,
            cloud_saves: false,
            save_path: String::new(),
            dlcs: Vec::new(),
            predownload_dismissed: String::new(),
            synced_playtime: None,
            comet: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RunnerType {
    #[default]
    Wine,
    Steam,
    Flatpak,
    Native,
}

string_enum!(RunnerType {
    Wine => "wine",
    Steam => "steam",
    Flatpak => "flatpak",
    Native => "native",
});

impl RunnerType {
    pub fn is_steam(self) -> bool {
        self == Self::Steam
    }

    pub fn is_wine(self) -> bool {
        self == Self::Wine
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct RunnerConfig {
    #[serde(alias = "runner_type", rename = "type")]
    pub runner_type: RunnerType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WineConfig {
    pub version: String,
    pub prefix: String,
    pub prefix_arch: String,
    #[serde(default)]
    pub map_mount_drive: bool,
    #[serde(default)]
    pub ntsync: bool,
    pub dxvk: bool,
    pub dxvk_version: String,
    pub vkd3d: bool,
    pub vkd3d_version: String,
    pub dxvk_nvapi: bool,
    pub dxvk_nvapi_version: String,
    pub fsr: bool,
    pub optiscaler: bool,
    pub battleye: bool,
    pub easyanticheat: bool,
    pub dpi_scaling: bool,
    pub dpi: u32,
    pub dll_overrides: IndexMap<String, String>,
    pub dll_override_sets: Vec<String>,
    pub audio_driver: String,
    pub graphics_driver: String,
}

impl Default for WineConfig {
    fn default() -> Self {
        Self {
            version: String::new(),
            prefix: String::new(),
            prefix_arch: "win64".into(),
            map_mount_drive: true,
            ntsync: true,
            dxvk: true,
            dxvk_version: dll_packs::BUILTIN.into(),
            vkd3d: true,
            vkd3d_version: dll_packs::BUILTIN.into(),
            dxvk_nvapi: true,
            dxvk_nvapi_version: dll_packs::BUILTIN.into(),
            fsr: false,
            optiscaler: false,
            battleye: true,
            easyanticheat: true,
            dpi_scaling: false,
            dpi: 96,
            dll_overrides: IndexMap::new(),
            dll_override_sets: Vec::new(),
            audio_driver: String::new(),
            graphics_driver: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CompanionWhen {
    Before,
    #[default]
    After,
    Wrap,
}

string_enum!(CompanionWhen {
    Before => "before",
    After => "after",
    Wrap => "wrap",
});

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LaunchConfig {
    pub args: Vec<String>,
    pub working_dir: String,
    pub command_prefix: String,
    pub pre_launch_script: String,
    pub post_exit_script: String,
    pub companion: String,
    pub companion_args: Vec<String>,
    pub companion_when: CompanionWhen,
    pub companion_delay: u32,
    pub env: IndexMap<String, String>,
    pub env_sets: Vec<String>,
    pub store_option: String,
}

pub const GAME_ARGS_ARG: &str = "${game_args}";

impl LaunchConfig {
    pub fn prune_companion(&mut self) {
        if self.companion.trim().is_empty() {
            self.companion.clear();
            self.companion_args.clear();
            self.companion_when = CompanionWhen::default();
            self.companion_delay = 0;
        }
    }

    pub fn companion_needs_wine(&self) -> bool {
        is_windows_executable(Path::new(&self.companion))
    }

    pub fn spliced_companion_args(&self) -> Vec<String> {
        self.splice_game_args(&self.companion_args)
    }

    pub fn splice_game_args(&self, args: &[String]) -> Vec<String> {
        args.iter()
            .flat_map(|a| match a.as_str() {
                GAME_ARGS_ARG => self.args.clone(),
                _ => vec![a.clone()],
            })
            .collect()
    }

    pub fn wrap_command(&self) -> Option<WrapCommand> {
        if self.companion_when != CompanionWhen::Wrap || self.companion.is_empty() {
            return None;
        }
        let command = [vec![self.companion.clone()], self.spliced_companion_args()].concat();
        Some(if self.companion_needs_wine() { WrapCommand::Wine(command) } else { WrapCommand::Host(command) })
    }
}

pub enum WrapCommand {
    Wine(Vec<String>),
    Host(Vec<String>),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GraphicsConfig {
    pub mangohud: bool,
    pub gpu: String,
    pub gamescope: GamescopeConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GamescopeConfig {
    pub enabled: bool,
    pub width: u32,
    pub height: u32,
    pub game_width: u32,
    pub game_height: u32,
    pub fps: u32,
    pub refresh_rate: u32,
    pub fullscreen: bool,
    pub borderless: bool,
    pub integer_scaling: bool,
    pub hdr: bool,
    pub filter: String,
    pub fsr_sharpness: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SystemConfig {
    pub gamemode: bool,
    pub prevent_sleep: bool,
    pub pulse_latency: bool,
    pub cpu_limit: u32,
    pub discord_rpc: bool,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            gamemode: false,
            prevent_sleep: true,
            pulse_latency: false,
            cpu_limit: 0,
            discord_rpc: false,
        }
    }
}

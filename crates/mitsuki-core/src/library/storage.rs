use super::config::SourceKind;
use super::game::{Game, Metadata, rfc3339_of};
use super::versions;
use crate::fs_util::write_atomic;
use crate::media::slugify;
use anyhow::{Context, Result, anyhow};
use fs_err as fs;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use toml::{de, ser};

fn toml_error_summary(err: &de::Error, contents: &str) -> String {
    let message = err.message();
    let Some(span) = err.span() else {
        return err.to_string().trim_end().replace("\nin ", " in ");
    };
    let before = &contents[..span.start];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let line = contents[line_start..].lines().next().unwrap_or_default();
    match line.split_once('=') {
        Some((key, _)) => format!("{message} in `{}`", key.trim()),
        None => format!("line {}: {message}", before.matches('\n').count() + 1),
    }
}

#[derive(Debug, Default)]
pub struct Library {
    pub game: Vec<Game>,
    pub load_errors: Vec<String>,
}

impl Library {
    pub fn game(&self, id: &str) -> Option<&Game> {
        self.game.iter().find(|g| g.id() == id)
    }

    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.game.iter().position(|g| g.id() == id)
    }

    fn game_files() -> Result<Vec<PathBuf>> {
        let dir = crate::library_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let mut files = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if path.extension().and_then(|s| s.to_str()) == Some("toml") && !name.starts_with('.') {
                files.push(path);
            }
        }
        Ok(files)
    }

    pub fn game_ids_by_app_id(kind: SourceKind) -> HashMap<String, String> {
        Self::game_files()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|path| fs::read_to_string(path).ok())
            .filter_map(|content| toml::from_str::<Game>(&content).ok())
            .filter(|game| game.source.kind == kind && !game.source.app_id.is_empty())
            .map(|game| (game.source.app_id, game.metadata.id))
            .collect()
    }

    pub fn load() -> Result<Self> {
        let mut games = Vec::new();
        let mut load_errors = Vec::new();

        for path in Self::game_files()? {
            match Self::load_game(&path) {
                Ok(mut game) => {
                    if game.metadata.added.is_empty() {
                        let t = fs::metadata(&path)
                            .ok()
                            .and_then(|m| m.created().or_else(|_| m.modified()).ok())
                            .unwrap_or(std::time::UNIX_EPOCH);
                        game.metadata.added = rfc3339_of(t);
                        if let Ok(contents) = Self::game_toml(&game) {
                            let _ = write_atomic(&path, contents);
                        }
                    }
                    games.push(game)
                }
                Err(e) => {
                    tracing::warn!("failed to load game: {e:#}");
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    load_errors.push(format!("{name}: {}", e.root_cause()));
                }
            }
        }

        versions::drop_broken_merges(&mut games);
        games.sort_by(|a, b| a.added_key().cmp(&b.added_key()));

        Ok(Self { game: games, load_errors })
    }

    fn load_game(path: &Path) -> Result<Game> {
        let contents = fs::read_to_string(path)?;
        toml::from_str(&contents)
            .map_err(|e| {
                let e = toml::from_str::<Metadata>(&contents).err().unwrap_or(e);
                anyhow!(toml_error_summary(&e, &contents))
            })
            .with_context(|| format!("parsing {}", path.display()))
    }

    pub fn load_game_by_id(id: &str) -> Result<Option<Game>> {
        Self::find_game_file_by_id(id)?.map(|path| Self::load_game(&path)).transpose()
    }

    fn game_toml(game: &Game) -> Result<String, ser::Error> {
        let contents = toml::to_string_pretty(game)?;
        Ok(contents.replace(
            "\n[source]\n",
            "\n# this section is used by mitsuki to identify a game and behave accordingly, please do not touch unless you know why\n[source]\n",
        ))
    }

    pub fn save_game(game: &Game) -> Result<()> {
        let dir = crate::library_dir();
        fs::create_dir_all(&dir)?;

        // renames keep the old filename
        let path = match Self::find_game_file_by_id(&game.metadata.id)? {
            Some(existing_path) => existing_path,
            None => {
                let filename = if game.runner.runner_type.is_steam() {
                    format!("steam_{}.toml", game.metadata.id)
                } else {
                    format!("{}_{}.toml", slugify(&game.metadata.name), game.metadata.id)
                };
                dir.join(filename)
            }
        };

        let contents = Self::game_toml(game)?;
        write_atomic(&path, contents).with_context(|| format!("writing {}", path.display()))?;

        Ok(())
    }

    fn find_game_file_by_id(id: &str) -> Result<Option<PathBuf>> {
        let suffix = format!("_{id}.toml");
        Ok(Self::game_files()?.into_iter().find(|path| {
            path.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|name| name.ends_with(&suffix))
        }))
    }

    pub fn remove_game_file(id: &str) -> Result<()> {
        if let Some(path) = Self::find_game_file_by_id(id)? {
            fs::remove_file(&path)?;
        }
        Ok(())
    }
}

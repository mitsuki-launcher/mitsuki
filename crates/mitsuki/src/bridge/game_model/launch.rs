use std::path::PathBuf;
use std::pin::Pin;
use std::process::Command;

use cxx_qt_lib::QString;

use mitsuki_core::launch::session;
use mitsuki_core::library::Game;
use mitsuki_core::media::{self, MediaType};
use mitsuki_core::store::cloud_saves::{self, SaveSide};
use mitsuki_core::template_vars::TemplateVars;
use mitsuki_core::wine_tools::{self, RunTarget, WineTool};
use mitsuki_core::{anyhow, game_logs, launch, log_files, prefixes, process, updates};

use crate::bridge::path_qstring;
use crate::dbus::inhibit;

impl super::qobject::GameModel {
    pub fn launch_game(mut self: Pin<&mut Self>, index: i32, option: &QString) -> bool {
        use cxx_qt::Threading;
        let Some(game) = self.game_with_store_option(index, option) else {
            tracing::warn!("launch_game: invalid index {}", index);
            return false;
        };

        if !session::claim(&game) {
            return false;
        }

        let qt = self.as_mut().qt_thread();
        std::thread::spawn(move || {
            let id = game.id().to_string();
            if !updates::hold_for_update(&game) && spawn_launch(game) {
                let _ = qt.queue(move |mut obj: Pin<&mut super::qobject::GameModel>| {
                    obj.as_mut().launch_proceeding(&QString::from(&id));
                });
            }
        });
        true
    }

    pub fn launch_game_force(&self, index: i32, option: &QString) -> bool {
        let Some(game) = self.game_with_store_option(index, option) else {
            tracing::warn!("launch_game_force: invalid index {}", index);
            return false;
        };
        session::claim(&game) && spawn_launch(game)
    }

    pub fn launch_keeping_save(&self, index: i32, option: &QString, side: &QString) -> bool {
        let Some(game) = self.game_with_store_option(index, option) else {
            tracing::warn!("launch_keeping_save: invalid index {}", index);
            return false;
        };
        let Ok(side) = side.to_string().parse::<SaveSide>() else {
            tracing::warn!("launch_keeping_save: unknown side '{}'", side);
            return false;
        };
        if !session::claim(&game) {
            return false;
        }

        std::thread::spawn(move || match cloud_saves::resolve(&game, side) {
            Ok(()) => {
                spawn_launch(game);
            }
            Err(e) => session::report_failure(&game, &e),
        });
        true
    }

    pub fn launch_options(&self, index: i32) -> QString {
        let options: Vec<_> = self
            .library
            .game
            .get(index as usize)
            .map(launch::options::list)
            .unwrap_or_default()
            .into_iter()
            .map(|o| serde_json::json!({ "id": o.id, "title": o.name }))
            .collect();
        QString::from(&serde_json::Value::from(options).to_string())
    }

    pub fn launch_choice_missing(&self, index: i32) -> bool {
        self.library
            .game
            .get(index as usize)
            .is_some_and(launch::options::choice_missing)
    }

    fn game_with_store_option(&self, index: i32, option: &QString) -> Option<Game> {
        let mut game = self.library.game.get(index as usize).cloned()?;
        if !option.is_empty() {
            game.launch.store_option = option.to_string();
        }
        Some(game)
    }

    pub fn launch_exe(&self, target: &QString, runner: &QString, prefix: &QString, show_logs: bool) -> bool {
        let log_id = target.to_string();
        let target = RunTarget::parse(&log_id);
        run_detached(
            target.command(&runner.to_string(), &prefix.to_string()),
            &target.label(),
            show_logs.then_some(&log_id),
        )
    }

    pub fn exe_needs_prefix_prep(&self, target: &QString, runner: &QString, prefix: &QString) -> bool {
        let target = RunTarget::parse(&target.to_string());
        prefixes::prefix_needs_bootstrap(&target.game(&runner.to_string(), &prefix.to_string()))
    }

    pub fn prepare_exe_prefix(self: Pin<&mut Self>, target: &QString, runner: &QString, prefix: &QString) {
        let target = RunTarget::parse(&target.to_string());
        self.bootstrap_in_background(target.game(&runner.to_string(), &prefix.to_string()));
    }

    pub fn launch_exe_in_game(&self, target: &QString, game_id: &QString, show_logs: bool) -> bool {
        let id = game_id.to_string();
        let Some(game) = self.library.game(&id) else {
            tracing::warn!("game '{}' not found", id);
            return false;
        };
        let log_id = target.to_string();
        let target = RunTarget::parse(&log_id);
        run_detached(
            wine_tools::build_wine_command(game, &target.tool()),
            &target.label(),
            show_logs.then_some(&log_id),
        )
    }

    pub fn run_target_label(&self) -> QString {
        QString::from(&RunTarget::parse(&self.run_exe_path().to_string()).label())
    }

    pub fn prefix_games_json(&self) -> QString {
        let games: Vec<_> = self
            .library
            .game
            .iter()
            .filter_map(|g| {
                let host = wine_tools::prefix_host(g)?;
                Some(serde_json::json!({
                    "id": g.metadata.id,
                    "title": g.metadata.name,
                    "image": media::resolve_image(&g.metadata.id, &g.metadata.coverart, &MediaType::Coverart),
                    "runner": host.wine.version,
                    "prefix": launch::prefix_path_for(&host),
                }))
            })
            .collect();
        QString::from(&serde_json::Value::from(games).to_string())
    }

    pub fn run_exe_path(&self) -> QString {
        QString::from(&std::env::var("MITSUKI_RUN_EXE").unwrap_or_default())
    }

    pub fn quit_now(&self) {
        unsafe { libc::_exit(0) }
    }

    pub fn stop_game(&self, game_id: &QString) {
        let id = game_id.to_string();
        tracing::info!("requesting stop for game '{}'", id);
        process::stop_game(&id);
    }

    pub fn run_wine_tool(&self, game_id: &QString, tool: &QString) {
        let id = game_id.to_string();
        let Some(game) = self.library.game(&id).cloned() else {
            tracing::warn!("game '{}' not found", id);
            return;
        };
        wine_tools::open(game, &tool.to_string());
    }

    pub fn run_wine_command(mut self: Pin<&mut Self>, game_id: &QString, command: &QString) {
        use cxx_qt::Threading;
        if self.wine_command_running {
            return;
        }
        let id = game_id.to_string();
        let Some(game) = self.library.game(&id).cloned() else {
            tracing::warn!("game '{}' not found", id);
            return;
        };
        let Some(tool) = WineTool::from_command_line(&command.to_string()) else {
            return;
        };
        self.as_mut().set_wine_command_running(true);
        let qt = self.as_mut().qt_thread();
        let line_qt = qt.clone();
        wine_tools::run_detached(
            game,
            tool,
            move |line| {
                let l = line.to_string();
                let _ = line_qt.queue(move |mut obj: Pin<&mut super::qobject::GameModel>| {
                    obj.as_mut().wine_command_output(&QString::from(&l));
                });
            },
            move |ok, err| {
                let _ = qt.queue(move |mut obj: Pin<&mut super::qobject::GameModel>| {
                    obj.as_mut().set_wine_command_running(false);
                    obj.as_mut().wine_command_finished(ok, &QString::from(&err));
                });
            },
        );
    }

    pub fn expand_vars(&self, text: &QString) -> QString {
        let vars = match self.draft.as_ref() {
            Some(draft) => TemplateVars::for_game(&draft.game),
            None => TemplateVars::global(),
        };
        QString::from(&vars.expand(&text.to_string()))
    }

    pub fn expand_global_vars(&self, text: &QString) -> QString {
        QString::from(&TemplateVars::global().expand(&text.to_string()))
    }

    pub fn expand_game_vars(&self, game_id: &QString, text: &QString) -> QString {
        let id = game_id.to_string();
        match self.library.game(&id) {
            Some(game) => QString::from(&TemplateVars::for_game(game).expand(&text.to_string())),
            None => text.clone(),
        }
    }

    pub fn run_wine_exe(&self, game_id: &QString, exe_path: &QString) {
        let id = game_id.to_string();
        let exe = exe_path.to_string();
        if exe.is_empty() {
            return;
        }
        let Some(game) = self.library.game(&id).cloned() else {
            tracing::warn!("game '{}' not found", id);
            return;
        };
        wine_tools::open_exe(game, PathBuf::from(exe));
    }

    pub fn check_exited_games(mut self: Pin<&mut Self>) {
        for game_id in process::take_exited_games() {
            inhibit::release(&game_id);
            self.as_mut().game_stopped(&QString::from(&game_id));
        }
    }

    pub fn drain_game_log_events(mut self: Pin<&mut Self>) {
        for id in game_logs::drain_dirty() {
            self.as_mut().game_log_appended(&QString::from(&id));
        }
    }

    pub fn game_log_since(&self, game_id: &QString, seq: u64) -> QString {
        let delta = game_logs::since(&game_id.to_string(), seq);
        QString::from(&serde_json::to_string(&delta).unwrap_or_default())
    }

    pub fn clear_game_log(&self, game_id: &QString) {
        game_logs::clear_log(&game_id.to_string());
    }

    pub fn save_game_log(&self, game_id: &QString) -> QString {
        let Some(game) = self.library.game(&game_id.to_string()) else {
            return QString::default();
        };
        log_files::save_game_log(game)
            .inspect_err(|e| tracing::error!("{e}"))
            .ok()
            .flatten()
            .map(|file| path_qstring(&file))
            .unwrap_or_default()
    }
}

fn spawn_launch(game: Game) -> bool {
    if let Err(e) = session::check_ready(&game) {
        session::report_failure(&game, &e);
        return false;
    }

    if game.system.prevent_sleep {
        inhibit::acquire(&game.metadata.id, &format!("Playing {}", game.metadata.name));
    }

    session::spawn(game);
    true
}

fn run_detached(cmd: anyhow::Result<Command>, name: &str, follow_as: Option<&String>) -> bool {
    cmd.and_then(|cmd| process::spawn_detached(cmd, name, follow_as.map(String::as_str)))
        .inspect_err(|e| tracing::error!("run-exe failed: {e:#}"))
        .is_ok()
}

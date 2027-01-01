use super::assemble::ResolvedLaunch;
use super::prefix::{prepare_epic_prefix, resolve_prefix};
use crate::gacha::{remote, strategies};
use crate::library::{Game, SourceKind};
use crate::store::epic::prerequisites;
use crate::store::gog;
use crate::{dll_packs, prefixes, runners};

pub(super) fn map_mount_drive(game: &Game) {
    if game.wine.map_mount_drive
        && game.runner.runner_type.is_wine()
        && let Err(e) = prefixes::map_mount_drive(&resolve_prefix(game), &game.metadata.exe)
    {
        tracing::warn!("mount drive for {}: {e:#}", game.metadata.name);
    }
}

pub(super) fn apply_module_params(game: &mut Game) {
    if game.source.kind != SourceKind::Gacha {
        return;
    }
    remote::wait_for_refresh();
    let name = &game.metadata.name;
    if let Err(e) = strategies::refresh_companion(game) {
        tracing::warn!("companion refresh for {name}: {e:#}");
    }
    match strategies::launch_params(game) {
        Ok(params) => params.apply_under(&mut game.launch),
        Err(e) => tracing::warn!("launch params for {name}: {e:#}"),
    }
}

pub(super) fn set_up_wine(game: &Game, config: &ResolvedLaunch) {
    if !game.runner.runner_type.is_wine() {
        return;
    }
    let env = &config.env;
    let wine_exe = config.wine_exe();
    let store_setup = match game.source.kind {
        SourceKind::Epic => {
            let _ = prepare_epic_prefix(game, &wine_exe, env);
            prerequisites::run_once(game, &wine_exe, env)
        }
        SourceKind::Gog => gog::script::run_install_scripts(game, &wine_exe, env),
        _ => Ok(()),
    };
    if let Err(e) = store_setup {
        tracing::warn!("store setup failed: {e:#} (launching anyway)");
    }

    if let Err(e) = dll_packs::inject_all(game, env) {
        tracing::warn!("dll pack injection failed: {} (launching anyway)", e);
    }

    // has to stay after inject_all since that one creates the prefix
    if game.source.kind == SourceKind::Gacha
        && let Err(e) = strategies::prepare_prefix(game)
    {
        tracing::warn!("prefix changes failed: {e:#} (launching anyway)");
    }

    let Some(runner_dir) = runners::runner_dir(&game.wine.version) else {
        return;
    };

    if let Err(e) = runners::bundled_layers::apply_for_launch(&runner_dir, game, env) {
        tracing::warn!("runner dll sync failed: {} (launching anyway)", e);
    }

    if runners::proton_monkey_patch::VARS.iter().any(|var| env.contains_key(*var)) {
        runners::proton_monkey_patch::ensure_installed(&runner_dir);
    }
}

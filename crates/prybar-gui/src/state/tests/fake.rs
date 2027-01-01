//! Stand-ins for studiomdl, Steam and the games config, so flows run
//! in tests without tools, network or the user's real config.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use prybar_service::tools::{Destination, Game};
use prybar_tools::compile::CompileReport;
use prybar_workshop::games::WORKSHOP_GAMES;
use prybar_workshop::{Progress, PublishReport, SteamStatus};

use crate::state::tools::Backend;

pub(crate) use super::fake_item::item;

pub(crate) fn backend() -> Backend {
    Backend {
        compile,
        compile_batch: super::batch::compile_batch,
        import: super::super::import::tests::import,
        download: super::fake_download::download,
        publish,
        games: |detect| Ok(games(if detect { 3 } else { 2 })),
        save: |g| Ok(vec![g]),
        status: |_| SteamStatus::Ready {
            user: "tester".into(),
        },
        items: |_| Ok(vec![item()]),
        addon: |dir| prybar_workshop::addon::check_addon(dir).map_err(|e| e.to_string()),
        avatar: |_| prybar_workshop::Avatar::new(2, 2, vec![200; 16]),
        thumb: |url| match url {
            "https://bad" => Err("no".into()),
            _ => Ok(PathBuf::from(url)),
        },
        history: super::fake_item::history,
        data_dir: super::fake_item::data_dir,
        targets: || prybar_service::tools::WorkshopGames {
            detected: WORKSHOP_GAMES.to_vec(),
            supported: WORKSHOP_GAMES.to_vec(),
            unsupported: Vec::new(),
        },
    }
}

/// Reports one progress step; a real upload gets id 42.
fn publish(
    spec: &prybar_workshop::spec::ItemSpec,
    dry: bool,
    progress: &mut dyn FnMut(&Progress),
) -> Result<PublishReport, String> {
    progress(&Progress {
        stage: "uploading".into(),
        done: 1,
        total: 2,
    });
    Ok(PublishReport {
        dry_run: dry,
        item_id: spec.item_id.or((!dry).then_some(42)),
        created: spec.item_id.is_none(),
        needs_legal_agreement: false,
    })
}

/// Prints three lines; a game named "Broken" fails the compile.
fn compile(
    game: &Game,
    _: &Path,
    to: &Destination,
    on_line: &mut dyn FnMut(&str),
    _: &AtomicBool,
) -> Result<CompileReport, String> {
    let dir = match to {
        Destination::Folder(dir) => dir.display().to_string(),
        _ => "/g".into(),
    };
    let log = [
        "Processing",
        "WARNING: no weights",
        "writing /g/models/x.mdl:",
    ];
    log.iter().for_each(|l| on_line(l));
    Ok(CompileReport {
        success: game.name != "Broken",
        exit_code: Some(0),
        errors: vec![],
        warnings: vec![],
        outputs: vec![format!("{dir}/models/x.mdl")],
        log: log.join("\n"),
    })
}

pub(crate) fn games(n: usize) -> Vec<Game> {
    ["Garry's Mod", "Team Fortress 2", "Broken"][..n]
        .iter()
        .map(|name| Game {
            name: (*name).into(),
            game_dir: PathBuf::from("/games").join(name),
            studiomdl: Some("/games/bin/studiomdl.exe".into()),
            hlmv: None,
            packer: None,
        })
        .collect()
}

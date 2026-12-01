//! Workshop download: items tick off as they land, reasons are kept.

use std::path::PathBuf;

use gpui::{AppContext as _, TestAppContext};
use prybar_workshop::games::WORKSHOP_GAMES;

use super::fake;
use crate::state::batch::ItemState;
use crate::state::{AppState, Tools};

fn with_game(cx: &mut TestAppContext) -> gpui::Entity<AppState> {
    cx.executor().allow_parking();
    let mut tools = Tools {
        backend: fake::backend(),
        ..Default::default()
    };
    tools.steam.games = Some(prybar_service::tools::WorkshopGames {
        detected: WORKSHOP_GAMES.to_vec(),
        supported: WORKSHOP_GAMES.to_vec(),
        unsupported: Vec::new(),
    });
    tools.steam.game = Some(4000);
    cx.new(|_| AppState {
        tools,
        ..AppState::default()
    })
}

#[gpui::test]
fn downloads_items_and_keeps_the_reason(cx: &mut TestAppContext) {
    let state = with_game(cx);
    let link = "https://steamcommunity.com/sharedfiles/filedetails/?id=1\n2".to_string();
    state.update(cx, |s, cx| {
        s.workshop_download(link, PathBuf::from("/dl"), cx)
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        let run = &s.batch.download;
        assert!(!run.running);
        assert_eq!((run.items.len(), run.finished()), (2, 2));
        assert_eq!(run.items[0].state, ItemState::Done);
        assert_eq!(
            run.items[1].state,
            ItemState::Failed("Access denied".into())
        );
        assert_eq!(run.out, Some(PathBuf::from("/dl")));
    });
}

#[gpui::test]
fn cancel_and_no_game_are_handled(cx: &mut TestAppContext) {
    let state = with_game(cx);
    state.update(cx, |s, cx| {
        s.workshop_download("1 3".into(), PathBuf::from("/dl"), cx);
        s.batch
            .download
            .cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        let states = s.batch.download.items.iter().map(|i| &i.state);
        assert!(states.clone().all(|st| *st != ItemState::Running));
    });
    state.update(cx, |s, cx| {
        s.tools.steam.game = None;
        s.batch.download = Default::default();
        s.workshop_download("1".into(), PathBuf::from("/dl"), cx);
    });
    state.read_with(cx, |s, _| assert!(!s.batch.download.running));
}

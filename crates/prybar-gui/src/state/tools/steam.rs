//! What the publish screen knows about Steam: is it ready, which items
//! the user already published, and the check of the chosen addon folder.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{Context, RenderImage};
use prybar_workshop::addon::AddonCheck;
use prybar_workshop::{ListedItem, SteamStatus};

use crate::state::AppState;

type Checked = Result<AddonCheck, String>;

#[derive(Default)]
pub struct SteamView {
    /// `None` while the check runs.
    pub status: Option<SteamStatus>,
    pub items: Vec<ListedItem>,
    /// Why the list could not be read, when Steam was ready.
    pub items_error: Option<String>,
    /// When `items` came from Steam, for the "read 5 min ago" tips.
    pub items_read: Option<std::time::SystemTime>,
    /// The folder the check is about, and what it found.
    pub addon: Option<(PathBuf, Checked)>,
    /// The folder whose check is still out; any other answer is stale.
    checking: Option<PathBuf>,
    /// An item was published while Steam was being asked, so that answer
    /// may be from before it: ask once more.
    pub(super) ask_again: bool,
    /// The account picture, read once and kept: it rarely changes and
    /// each read wakes the Steam API.
    pub avatar: Option<Arc<RenderImage>>,
    pub catalog: super::Catalog,
    /// Supported games and the installed ones; `None` until first asked.
    pub games: Option<prybar_service::tools::WorkshopGames>,
    /// App id of the game the page shows; follows the user's pick.
    pub game: Option<u32>,
}

impl SteamView {
    /// What the state means for the user, what to do about it, and
    /// whether it is good news. `None` while the check runs.
    pub fn sentence(&self) -> (String, Option<bool>) {
        let bad = |text: &str| (text.to_owned(), Some(false));
        match &self.status {
            None => ("Checking Steam…".to_owned(), None),
            Some(SteamStatus::Ready { user }) => (
                format!("Steam is ready, logged in as {user}. Publishing works."),
                Some(true),
            ),
            Some(SteamStatus::NotRunning) => {
                bad("Steam is not running. Start Steam, then click to check again.")
            }
            Some(SteamStatus::NotLoggedIn) => {
                bad("Steam is open but no one is logged in. Log in, then click to check again.")
            }
            Some(SteamStatus::NotOwned) => {
                let name = self.target().map_or("this game", |g| g.name);
                bad(&format!(
                    "This Steam account does not own {name}, so it cannot publish for it."
                ))
            }
            Some(SteamStatus::Disabled) => {
                bad("This build has no Steam Workshop support. Dry run still checks everything.")
            }
        }
    }
}

impl AppState {
    /// Read-only Steam calls off the UI thread; Retry calls it again.
    pub fn refresh_steam(&mut self, cx: &mut Context<Self>) {
        if self.tools.steam.status.is_none() && self.tools.steam_started {
            return;
        }
        self.tools.steam_started = true;
        self.tools.steam.status = None;
        let b = self.tools.backend;
        let want_avatar = self.tools.steam.avatar.is_none();
        let chosen = self.tools.steam.game;
        let work = cx
            .background_executor()
            .spawn(async move { super::ask::ask(b, chosen, want_avatar) });
        cx.spawn(async move |this, cx| {
            let (games, game, answer) = work.await;
            let _ = this.update(cx, |st, cx| st.answered(games, game, answer, cx));
        })
        .detach();
        cx.notify();
    }

    /// Checks an addon folder when the content path names one; a `.gma`
    /// or an empty path clears the panel.
    pub fn check_content(&mut self, path: &str, cx: &mut Context<Self>) {
        let path = PathBuf::from(path.trim());
        // Called on every redraw of the field, so stay quiet when nothing changes.
        let gma = self.tools.steam.gma();
        if !gma || !path.is_dir() {
            self.tools.steam.checking = None;
            if self.tools.steam.addon.take().is_some() {
                cx.notify();
            }
            return;
        }
        let steam = &mut self.tools.steam;
        let known = steam.addon.as_ref().filter(|_| steam.checking.is_none());
        if known.map(|a| &a.0).or(steam.checking.as_ref()) == Some(&path) {
            return;
        }
        steam.checking = Some(path.clone());
        let check = self.tools.backend.addon;
        let dir = path.clone();
        let work = cx.background_executor().spawn(async move { check(&dir) });
        cx.spawn(async move |this, cx| {
            let found = work.await;
            let _ = this.update(cx, |st, cx| st.content_checked(path, found, cx));
        })
        .detach();
    }

    /// Kept only while the field still names that folder.
    fn content_checked(&mut self, path: PathBuf, found: Checked, cx: &mut Context<Self>) {
        let steam = &mut self.tools.steam;
        if steam.checking.as_ref() == Some(&path) {
            (steam.checking, steam.addon) = (None, Some((path, found)));
            cx.notify();
        }
    }
}

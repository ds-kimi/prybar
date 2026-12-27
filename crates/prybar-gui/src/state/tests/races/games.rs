use gpui::TestAppContext;
use prybar_service::tools::Game;

use crate::state::tests::{fake, fake_state};

/// What the real config does: the saved game goes to the end.
fn save(game: Game) -> Result<Vec<Game>, String> {
    let mut list = fake::games(3);
    list.retain(|g| g.name != game.name);
    list.push(game);
    Ok(list)
}

/// Saving a game reorders the list; the picked and the edited game stay.
#[gpui::test]
fn saving_keeps_the_picked_and_edited_game(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    state.update(cx, |s, cx| {
        s.tools.backend.save = save;
        s.tools.games = fake::games(3);
        (s.tools.game, s.tools.editing) = (0, Some(0));
        s.save_game(s.tools.games[0].clone(), cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        let name = |ix: usize| s.tools.games[ix].name.as_str();
        assert_eq!(name(s.tools.game), "Garry's Mod");
        assert_eq!(s.tools.editing.map(name), Some("Garry's Mod"));
    });
}

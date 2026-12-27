use super::bundle::request;
use super::support::pack;
use super::tree;
use prybar_service::deps::bundle;
use prybar_service::ExitCode;

/// `pak01_dir.vpk:models/test/box.mdl` of the game itself.
#[test]
fn a_stock_model_is_stock_also_when_named_in_the_game_vpk() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, game) = (tmp.path().join("src"), tmp.path().join("game"));
    tree::tree(&src);
    let vpk = game.join("pak01_dir.vpk");
    pack(&src, &vpk);
    let mut req = request(&src, &game, &tmp.path().join("out"));
    req.models = vec![format!("{}:models/test/box.mdl", vpk.display())];
    req.skip_game = true;
    let b = bundle(&req).unwrap();
    assert!(b.files.is_empty() && b.skipped.len() == 9, "{b:?}");
    // Nothing left to pack: said so, not an I/O error on a temp folder.
    for name in ["out.gma", "out.vpk"] {
        req.out = tmp.path().join(name);
        let e = bundle(&req).unwrap_err();
        assert_eq!(e.exit_code(), ExitCode::Usage, "{e}");
        assert!(e.to_string().contains(name) && !req.out.exists(), "{e}");
    }
}

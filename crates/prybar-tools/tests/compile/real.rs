use std::path::Path;

use prybar_tools::compile::compile;
use prybar_tools::config::{game_from_install, KNOWN_GAMES};
use prybar_tools::paths::gmod_dir;
use prybar_tools::runner::Runner;

/// Our own one-triangle model, so no game asset is involved.
const SMD: &str = "version 1\nnodes\n0 \"root\" -1\nend\nskeleton\ntime 0\n\
0 0 0 0 0 0 0\nend\ntriangles\nprybar_tri\n\
0 0 0 0 0 0 1 0 0\n0 10 0 0 0 0 1 1 0\n0 0 10 0 0 0 1 0 1\nend\n";
const QC: &str = "$modelname \"prybar_test/tri.mdl\"\n$cdmaterials \"models/prybar_test\"\n\
$body \"body\" \"tri.smd\"\n$sequence \"idle\" \"tri.smd\"\n";
/// The other sides of a corner: a flat triangle has no hull.
const SIDES: &str = "prybar_tri\n\
0 0 0 0 0 -1 0 0 0\n0 10 0 0 0 -1 0 1 0\n0 0 10 0 0 -1 0 0 1\n\
prybar_tri\n0 0 0 0 0 -1 0 0 0\n0 0 10 0 0 -1 0 1 0\n0 10 0 0 0 -1 0 0 1\n\
prybar_tri\n0 10 0 0 1 1 1 0 0\n0 0 0 10 1 1 1 1 0\n0 0 10 0 1 1 1 0 1\nend\n";

fn write_sources(dir: &Path) {
    std::fs::write(dir.join("tri.smd"), SMD).unwrap();
    std::fs::write(dir.join("tri.qc"), QC).unwrap();
    // A scratch game dir keeps the compiled model out of the real install.
    std::fs::create_dir_all(dir.join("game")).unwrap();
    let info = "\"GameInfo\"\n{\n game \"prybar\"\n FileSystem\n {\n  SearchPaths\n  {\n   Game |gameinfo_path|.\n  }\n }\n}\n";
    std::fs::write(dir.join("game").join("gameinfo.txt"), info).unwrap();
}

/// Done-criterion: a synthetic QC compiles with GMod studiomdl.
#[test]
fn compiles_one_triangle_with_gmod_studiomdl() {
    let tool = gmod_dir().and_then(|r| game_from_install(&KNOWN_GAMES[0], &r)?.studiomdl);
    let Some(studiomdl) = tool.filter(|_| cfg!(windows)) else {
        eprintln!("skip: no GMod studiomdl.exe (or not Windows; Wine run not tested here)");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    write_sources(tmp.path());
    let game = tmp.path().join("game");
    let qc = tmp.path().join("tri.qc");
    let report = compile(&Runner::Native, &studiomdl, &game, &qc).unwrap();
    assert!(report.success, "{}", report.log);
    let mdl = game.join("models").join("prybar_test").join("tri.mdl");
    assert!(mdl.is_file(), "no output at {}", mdl.display());
    eprintln!("compiled, {} warnings", report.warnings.len());
}

/// Every file on disk is an output, by its real path: studiomdl has its
/// own line for the `.vtx`, none for the `.phy`, names the `.ani` from the game folder and
/// prints accents in the code page of the PC, not as UTF-8.
#[test]
fn outputs_are_the_files_on_disk() {
    let tool = gmod_dir().and_then(|r| game_from_install(&KNOWN_GAMES[0], &r)?.studiomdl);
    let Some(studiomdl) = tool.filter(|_| cfg!(windows)) else {
        eprintln!("skip: no GMod studiomdl.exe (or not Windows)");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("caf\u{e9} dir");
    std::fs::create_dir(&dir).unwrap();
    write_sources(&dir);
    let qc = dir.join("tri.qc");
    let hull = SMD.strip_suffix("end\n").unwrap();
    std::fs::write(dir.join("hull.smd"), format!("{hull}{SIDES}")).unwrap();
    let more = "$animblocksize 1\n$sequence \"b\" \"tri.smd\" loop\n$collisionmodel \"hull.smd\"\n";
    std::fs::write(&qc, format!("{QC}{more}")).unwrap();
    let game = dir.join("game");
    let report = compile(&Runner::Native, &studiomdl, &game, &qc).unwrap();
    assert!(report.success, "{}", report.log);
    let made = std::fs::read_dir(game.join("models/prybar_test")).unwrap();
    assert_eq!(report.outputs.len(), made.count(), "{:?}", report.outputs);
    let real = |p: &String| Path::new(p).is_file();
    assert!(report.outputs.iter().all(real), "{:?}", report.outputs);
}

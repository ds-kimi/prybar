use gpui::TestAppContext;

use super::super::{forms, window};
use super::click;
use crate::state::tools::CompileOutcome;
use crate::state::Screen;

/// Another folder needs a path first; the models then go there.
#[gpui::test]
fn compile_into_a_chosen_folder(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    let tmp = tempfile::tempdir().expect("tempdir");
    let qc = tmp.path().join("a.qc");
    std::fs::write(&qc, "$modelname x.mdl\n").expect("qc written");
    state.update(&mut cx, |s, cx| s.navigate(Screen::Compile, cx));
    cx.run_until_parked();
    let f = forms(&mut cx);
    f.qc.update(&mut cx, |i, cx| i.set_text(&qc.display().to_string(), cx));
    click(&mut cx, "pb-to-folder");
    click(&mut cx, "pb-compile");
    let outcome = state.read_with(&cx, |s, _| s.tools.compile.outcome.clone());
    assert_eq!(outcome, None, "no folder yet");
    let out = tmp.path().display().to_string();
    f.compile_out.update(&mut cx, |i, cx| i.set_text(&out, cx));
    cx.run_until_parked();
    click(&mut cx, "pb-compile");
    let outcome = state.read_with(&cx, |s, _| s.tools.compile.outcome.clone());
    let want = CompileOutcome::Built {
        outputs: vec![format!("{out}/models/x.mdl")],
        warnings: 0,
    };
    assert_eq!(outcome, Some(want));
}

/// A folder is as good as a QC in the field, and compiles as a batch.
#[gpui::test]
fn compile_a_folder_from_its_field(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (state, mut cx) = window(cx, false);
    let tmp = tempfile::tempdir().expect("tempdir");
    std::fs::write(tmp.path().join("a.qc"), "$modelname x.mdl\n").expect("qc written");
    state.update(&mut cx, |s, cx| s.navigate(Screen::Compile, cx));
    cx.run_until_parked();
    let f = forms(&mut cx);
    let folder = tmp.path().display().to_string();
    f.qc.update(&mut cx, |i, cx| i.set_text(&folder, cx));
    cx.run_until_parked();
    click(&mut cx, "pb-compile");
    let items = state.read_with(&cx, |s, _| s.batch.compile.items.len());
    assert_eq!(items, 1);
}

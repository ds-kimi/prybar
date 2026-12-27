//! Answers of the render thread that come late, or never again.

use gpui::{AppContext as _, TestAppContext};

use super::super::frame::pump;
use super::super::*;
use crate::viewport::render::Frame;

/// A frame of the model just closed must not come back as the picture
/// of the next one.
#[gpui::test]
async fn a_frame_of_the_model_before_is_dropped(cx: &mut TestAppContext) {
    let v = cx.new(|_| Viewport::default());
    v.update(cx, |v, cx| {
        v.show(Some(std::path::PathBuf::from("next.mdl").into()), cx);
        let late = Frame {
            width: 1,
            height: 1,
            bgra: vec![0; 4],
            ms: 1.0,
        };
        v.accept(Output::Frame(late), cx);
        assert_eq!(v.status, Status::Loading);
        assert!(v.image.is_none());
    });
}

/// Without a GPU, or once it is lost, the thread ends; the next build
/// tries again instead of waiting for a thread that is gone.
#[gpui::test]
async fn an_ended_render_thread_is_replaced(cx: &mut TestAppContext) {
    // The render thread is a real one and may answer at any time.
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    let sample = crate::sample::write(dir.path()).unwrap();
    let v = cx.new(|_| Viewport::default());
    let (ended, rx) = async_channel::bounded::<Output>(1);
    drop(ended);
    v.update(cx, |v, cx| {
        v.worker = Some(Worker::spawn());
        v.tasks.push(pump(rx, cx));
    });
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.worker.is_none()));
    v.update(cx, |v, cx| v.show(Some(sample.model.into()), cx));
    cx.run_until_parked();
    // On a CI machine without a GPU the new thread may have said so and
    // ended by now: only a thread started again can give that answer.
    let no_gpu = |s: &Status| matches!(s, Status::Failed(e) if e.starts_with("No GPU"));
    assert!(v.read_with(cx, |v, _| v.worker.is_some() || no_gpu(&v.status)));
}

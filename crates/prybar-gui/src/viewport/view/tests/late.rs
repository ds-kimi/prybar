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
    assert!(v.read_with(cx, |v, _| v.worker.is_some()));
}

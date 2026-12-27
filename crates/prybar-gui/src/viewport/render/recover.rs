//! What a failed frame leaves behind. Skipped where there is no GPU.

use super::tests::{request, sample_scene};
use super::*;

/// A read that timed out leaves its buffer waiting to be mapped.
#[test]
fn a_failed_read_does_not_spoil_the_next_frame() {
    let mut r = match Renderer::new() {
        Ok(r) => r,
        Err(e) => return eprintln!("skipped: {e}"),
    };
    let scene = sample_scene();
    r.set_scene(&scene);
    let req = request(&scene, 64, 48);
    r.render(&req).unwrap();
    let stuck = &r.targets.as_ref().unwrap().readback;
    stuck.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    assert!(r.render(&req).is_err());
    let next = r.render(&req).or_else(|_| r.render(&req));
    assert!(next.is_ok(), "{:?}", next.err());
}

#[test]
fn a_lost_device_is_noticed() {
    let mut r = match Renderer::new() {
        Ok(r) => r,
        Err(e) => return eprintln!("skipped: {e}"),
    };
    let scene = sample_scene();
    r.set_scene(&scene);
    r.gpu.device.destroy();
    let failed = r.render(&request(&scene, 64, 48)).is_err();
    let lost = r.gpu.is_lost();
    assert!(failed && lost, "failed {failed}, lost {lost}");
}

/// One texture the GPU refuses must not fail the frames of the model.
#[test]
fn a_texture_with_too_many_mips_still_draws() {
    let mut r = match Renderer::new() {
        Ok(r) => r,
        Err(e) => return eprintln!("skipped: {e}"),
    };
    let scene = sample_scene();
    r.set_scene(&scene);
    let level = |side: u32| prybar_vtf::Image {
        width: side,
        height: side,
        rgba: vec![200; (side * side * 4) as usize],
    };
    let set = vec![vec![level(2), level(1), level(1), level(1)]];
    r.materials.update(&r.gpu, gpu::material::Change::All(&set));
    let frame = r.render(&request(&scene, 64, 48));
    assert!(frame.is_ok(), "{:?}", frame.err());
}

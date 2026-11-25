use glam::Vec3;
use prybar_scene::material::Alpha;

use crate::camera::Camera;
use crate::surface::{checker, Surface};

/// Light that reaches every face, so the sides away from the key light
/// still show their texture.
const AMBIENT: f32 = 0.4;
const KEY: f32 = 0.6;

/// The straight RGBA of one fragment; `None` when an alpha test cuts it
/// out. The missing checker is unlit so it reads the same at any angle.
pub(super) fn shade(cam: &Camera, s: &Surface, uv: [f32; 2], n: Vec3) -> Option<[u8; 4]> {
    let Some(tex) = &s.texture else {
        return Some(checker(uv));
    };
    let c = tex.sample(uv);
    let alpha = match s.alpha {
        Alpha::Opaque => 1.0,
        Alpha::Mask(cut) => {
            let cut = if cut.is_finite() {
                cut.clamp(0.0, 1.0)
            } else {
                0.5
            };
            if c[3] < cut {
                return None;
            }
            1.0
        }
        Alpha::Blend => c[3],
    };
    let lit = AMBIENT + KEY * facing(cam, n);
    let to = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some([to(c[0] * lit), to(c[1] * lit), to(c[2] * lit), to(alpha)])
}

/// How much the key light hits a normal, 0 to 1. Faces are lit from the
/// side the camera sees; a missing normal gets half light.
fn facing(cam: &Camera, n: Vec3) -> f32 {
    let n = n.normalize_or_zero();
    if n == Vec3::ZERO {
        return 0.5;
    }
    let n = if n.dot(cam.toward_eye) < 0.0 { -n } else { n };
    n.dot(cam.light).max(0.0)
}

/// `src` over `dst`, both straight alpha.
pub(super) fn over(dst: &mut [u8; 4], src: [u8; 4]) {
    let (sa, da) = (f32::from(src[3]) / 255.0, f32::from(dst[3]) / 255.0);
    let out = sa + da * (1.0 - sa);
    if out <= 0.0 {
        *dst = [0; 4];
        return;
    }
    for c in 0..3 {
        let v = (f32::from(src[c]) * sa + f32::from(dst[c]) * da * (1.0 - sa)) / out;
        dst[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    dst[3] = (out * 255.0).round() as u8;
}

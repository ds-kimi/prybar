use prybar_gltf::Iris;

use super::vmt;

/// `path` as the iris of an eye, when the material is one: other shaders
/// ignore `$iris`. Old hardware's names (`Eyes_dx8`) count.
pub fn iris(chain: &[String], path: String) -> Option<Iris> {
    let shader = vmt::shader(chain.last()?)?.to_ascii_lowercase();
    let named = |name: &str| shader == name || shader.starts_with(&format!("{name}_"));
    let refract = named("eyerefract");
    (refract || named("eyes")).then_some(Iris { path, refract })
}

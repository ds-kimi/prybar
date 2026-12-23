// limits: allow fns -- one type; its fields are private to these steps
use std::collections::HashMap;

use prybar_gltf::convention::Names;
use prybar_import::{clean_name, Import, Map};
use prybar_io::safe_join;
use prybar_vtf::Image;

use super::{picture, MaterialsReport, Target, WrittenTexture};
use crate::texture::{encode_image, write_file, EncodeSettings, FlagEdit};
use crate::Result;

/// What one VTF holds.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    /// `None` is a plain color.
    pub map: Option<Map>,
    pub color: [f32; 4],
    /// How strong it is, for a normal map.
    pub normal: Option<f32>,
}

/// [`Paint`], its numbers as bits so it can be looked up.
type Key = (Option<Map>, [u32; 4], Option<u32>);

/// The image of a [`Paint`] could not be read; the report says why.
struct Unreadable;

/// The VTFs written so far: materials that share an image share its file.
pub struct Textures<'a> {
    pub import: &'a Import,
    pub to: &'a Target<'a>,
    known: HashMap<Key, Option<String>>,
    names: Names,
    pub report: MaterialsReport,
}

impl<'a> Textures<'a> {
    pub fn new(import: &'a Import, to: &'a Target<'a>) -> Self {
        Textures {
            import,
            to,
            known: HashMap::new(),
            names: Names::default(),
            report: MaterialsReport::default(),
        }
    }

    pub fn warn(&mut self, text: String) {
        if !self.report.warnings.contains(&text) {
            self.report.warnings.push(text);
        }
    }

    /// The engine path of `paint`, written near `wanted` on first use.
    /// `None` for a normal map that cannot be read.
    pub fn get(&mut self, paint: Paint, wanted: &str) -> Result<Option<String>> {
        let strength = paint.normal.map(f32::to_bits);
        let key = (paint.map, paint.color.map(f32::to_bits), strength);
        if let Some(known) = self.known.get(&key) {
            return Ok(known.clone());
        }
        let path = match self.pixels(&paint) {
            Ok((image, nearest)) => self.write(image, (&paint, nearest), wanted)?,
            // Under a name of its own: never over a good texture.
            Err(_) if paint.normal.is_none() => {
                let wanted = format!("{wanted}_missing");
                self.write(picture::checker(), (&paint, true), &wanted)?
            }
            Err(_) => None,
        };
        self.known.insert(key, path.clone());
        Ok(path)
    }
}

impl Textures<'_> {
    /// The pixels as Source wants them, and whether to keep them hard.
    fn pixels(&mut self, paint: &Paint) -> std::result::Result<(Image, bool), Unreadable> {
        let picture = paint.map.map(|m| &self.import.images[m.image]);
        let mut image = match picture.map(|p| (p, picture::decode(p))) {
            None => picture::white(),
            Some((_, Ok(image))) => image,
            Some((picture, Err(why))) => {
                let instead = match paint.normal.is_some() {
                    true => "the normal map was left out",
                    false => "a pink and black checker stands in",
                };
                let name = &picture.name;
                self.warn(format!(
                    "Image {name:?} could not be read ({why}): {instead}"
                ));
                return Err(Unreadable);
            }
        };
        if let Some(strength) = paint.normal {
            image.flip_green();
            if strength != 1.0 {
                image.strengthen(strength);
            }
        } else if paint.color != [1.0; 4] {
            image.tint(paint.color);
        }
        Ok((image, paint.map.is_some_and(|m| m.nearest)))
    }

    fn write(
        &mut self,
        image: Image,
        (paint, nearest): (&Paint, bool),
        wanted: &str,
    ) -> Result<Option<String>> {
        let path = self.free(&clean_name(wanted));
        let vtf = format!("materials/{path}.vtf");
        let Some(file) = safe_join(self.to.out, &vtf) else {
            self.warn(format!("Texture {path:?} has a name no file can have"));
            return Ok(None);
        };
        let made = encode_image(image, None, &settings(paint, nearest))?;
        write_file(&file, &made.bytes)?;
        if let Some([w, h]) = made.resized_from {
            let now = format!("{}x{}", made.width, made.height);
            let fix = format!("{vtf} was resized from {w}x{h} to {now}, a power of two");
            self.report.fixes.push(fix);
        }
        let image = paint.map.map(|m| self.import.images[m.image].name.clone());
        self.report.textures.push(WrittenTexture {
            vtf,
            file,
            image,
            width: made.width,
            height: made.height,
            format: prybar_vtf::format_name(made.options.format.id()),
        });
        Ok(Some(path))
    }

    /// `wanted`, numbered while another texture has it. One the game has
    /// counts unless overwriting: other models may use it. One an earlier
    /// import made is ours, also when it was copied to the game since.
    fn free(&mut self, wanted: &str) -> String {
        loop {
            let path = self.names.unique(wanted, "models/texture");
            let vtf = format!("materials/{path}.vtf");
            let ours = safe_join(self.to.out, &vtf).is_some_and(|f| f.is_file());
            if self.to.overwrite || ours || self.to.sources.locate(&vtf).is_none() {
                return path;
            }
        }
    }
}

fn settings(paint: &Paint, nearest: bool) -> EncodeSettings {
    let [s, t] = paint.map.map_or([false; 2], |m| m.clamp);
    let flags = [("clamp_s", s), ("clamp_t", t), ("point_sample", nearest)];
    let set = flags.iter().filter(|f| f.1).map(|f| f.0.to_owned());
    EncodeSettings {
        normal: Some(paint.normal.is_some()),
        flags: FlagEdit {
            set: set.collect(),
            clear: Vec::new(),
        },
        resize_pot: true,
        ..EncodeSettings::default()
    }
}

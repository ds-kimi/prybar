//! Writing the PNGs of one skin family, each texture once.

use super::manifest::{header_hex, Manifest, Use, WorkTexture, FORMAT};
use super::{naming, png};
use crate::skin::report::{is_base, SkinMaterial, SkinReport, SkinTexture, VtfFacts};
use crate::texture::Sources;
use crate::Result;
use prybar_mdl::ModelIr;
use prybar_vtf::Image;
use std::collections::HashSet;
use std::path::Path;

pub struct Out<'a> {
    pub dir: &'a Path,
    sources: &'a Sources,
    all_maps: bool,
    pub man: Manifest,
    pub notes: Vec<String>,
    /// File names already used, lowercase: two materials with one name
    /// in different folders must not overwrite each other's PNG.
    pub taken: HashSet<String>,
}

impl<'a> Out<'a> {
    pub fn new(dir: &'a Path, sources: &'a Sources, all_maps: bool, rep: &SkinReport) -> Self {
        let materials = (rep.materials.iter())
            .filter_map(|m| {
                Some(super::WorkMaterial {
                    index: m.index,
                    name: m.name.clone(),
                    vmt: m.vmt.clone()?,
                    text: m.chain.first()?.clone(),
                    families: m.families.clone(),
                })
            })
            .collect();
        let man = Manifest {
            format: FORMAT,
            model: rep.model.clone(),
            materials,
            ..Default::default()
        };
        #[rustfmt::skip]
        return Out { dir, sources, all_maps, man, notes: Vec::new(), taken: HashSet::new() };
    }

    /// The PNGs of family `f`; textures met in an earlier family are
    /// listed, not written again.
    pub fn family(&mut self, ir: &ModelIr, rep: &SkinReport, f: usize) -> Result<()> {
        let mut fam = super::FamilyFiles {
            index: f,
            ..Default::default()
        };
        let name = |&m: &usize| {
            rep.materials
                .get(m)
                .map_or(String::new(), |m| m.name.clone())
        };
        fam.materials = rep.families[f].iter().map(name).collect();
        for mi in rep.family_materials(f) {
            let m = &rep.materials[mi];
            let wanted = |t: &&SkinTexture| self.all_maps || is_base(&t.param);
            for t in m.textures.iter().filter(wanted).collect::<Vec<_>>() {
                if let Some(file) = self.texture(ir, rep, (f, m), t)? {
                    if !fam.files.contains(&file) {
                        fam.files.push(file);
                    }
                }
            }
        }
        self.man.families.push(fam);
        Ok(())
    }

    /// The work file of `t`, written when new; `None` when it cannot be
    /// extracted (the reason goes to the notes).
    fn texture(
        &mut self,
        ir: &ModelIr,
        rep: &SkinReport,
        (f, m): (usize, &SkinMaterial),
        t: &SkinTexture,
    ) -> Result<Option<String>> {
        #[rustfmt::skip]
        let use_ = Use { material: m.name.clone(), param: t.param.clone() };
        if let Some(w) = self.man.textures.iter_mut().find(|w| w.vtf == t.path) {
            if !w.uses.contains(&use_) {
                w.uses.push(use_);
            }
            return Ok(Some(w.file.clone()));
        }
        let Some((img, raw, facts)) = self.decode(t) else {
            return Ok(None);
        };
        let file = naming::name(&mut self.taken, f, &m.name, &t.param);
        let bytes = png::encode(&img)?;
        naming::save(self.dir, &file, &bytes)?;
        #[rustfmt::skip]
        let mut w = WorkTexture { file: file.clone(), vtf: t.path.clone(), uses: vec![use_], alpha_role: t.alpha_role, original: facts, header: header_hex(&raw), hash: png::hash(&bytes), alpha_hash: png::alpha_hash(&img), uv_template: None };
        if is_base(&t.param) {
            w.uv_template = Some(naming::template(self, ir, &rep.families, m.index, &w)?);
        }
        self.man.textures.push(w);
        Ok(Some(file))
    }

    /// The top mip of `t` with the file bytes and header facts. Animated,
    /// cubemap and volume textures are left out: they are never
    /// re-encoded, so editing them would lead nowhere.
    fn decode(&mut self, t: &SkinTexture) -> Option<(Image, Vec<u8>, VtfFacts)> {
        let skip = |why: String| format!("{} not extracted: {why}", t.path);
        let facts = match (&t.vtf, &t.error) {
            (Some(v), _) if v.frames > 1 || v.faces > 1 || v.depth > 1 => {
                let kind = if v.faces > 1 {
                    "a cubemap"
                } else {
                    "animated or a volume"
                };
                self.notes.push(skip(format!("{kind}, never re-encoded")));
                return None;
            }
            (Some(v), _) => v.clone(),
            (None, e) => {
                self.notes.push(skip(e.clone().unwrap_or_default()));
                return None;
            }
        };
        let read = self.sources.read(&t.path).ok().flatten()?;
        let vtf = prybar_vtf::Vtf::parse(read.bytes.clone());
        match vtf.and_then(|v| v.decode(0)) {
            Ok(img) => Some((img, read.bytes, facts)),
            Err(e) => {
                self.notes.push(skip(e.to_string()));
                None
            }
        }
    }
}

//! The Import screen's text fields.

use gpui::{App, Entity};

use super::exports::temp;
use super::forms::field;
use crate::designs::input::{any, TextInput};
use crate::state::checks;
use crate::state::import::Request;

#[derive(Clone)]
pub struct ImportInputs {
    /// A `.glb`, `.gltf` or `.blend`, or a folder of them.
    pub input: Entity<TextInput>,
    pub out: Entity<TextInput>,
    pub like: Entity<TextInput>,
    pub name: Entity<TextInput>,
    pub scale: Entity<TextInput>,
    pub fps: Entity<TextInput>,
}

impl ImportInputs {
    pub fn new(cx: &mut App) -> Self {
        let out = temp("import");
        ImportInputs {
            input: field(cx, "/path/to/model.glb", "", false, checks::import_input),
            out: field(cx, "/path/to/output", &out, false, checks::out_dir),
            like: field(cx, "/path/to/original.mdl", "", false, checks::like),
            name: field(cx, "props/crate.mdl", "", false, any),
            scale: field(cx, "1", "", false, checks::above_zero),
            fps: field(cx, "30", "", false, checks::above_zero),
        }
    }

    /// Something to import is named and no field has an error.
    pub fn ready(&self, cx: &App) -> bool {
        let all = [
            &self.input,
            &self.out,
            &self.like,
            &self.name,
            &self.scale,
            &self.fps,
        ];
        let named = !self.input.read(cx).text().trim().is_empty();
        named && all.iter().all(|i| i.read(cx).error().is_none())
    }

    /// One of the fields under More options has an error.
    pub fn folded_error(&self, cx: &App) -> bool {
        let folded = [&self.like, &self.name, &self.scale, &self.fps];
        folded.iter().any(|i| i.read(cx).error().is_some())
    }

    pub fn request(&self, cx: &App) -> Request {
        let text = |i: &Entity<TextInput>| i.read(cx).text().trim().to_owned();
        let given = |i| Some(text(i)).filter(|t| !t.is_empty());
        Request {
            input: text(&self.input),
            out: text(&self.out).into(),
            like: given(&self.like),
            name: given(&self.name),
            scale: given(&self.scale).and_then(|t| t.parse().ok()),
            fps: given(&self.fps).and_then(|t| t.parse().ok()),
        }
    }
}

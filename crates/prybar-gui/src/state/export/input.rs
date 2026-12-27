//! What the Export screen works on: a picked folder, else the selected
//! document.

use crate::state::{AppState, Document};

impl AppState {
    /// The folder, the model, or every model of a selected package (an
    /// empty inner path after `:`), as the service takes inputs.
    pub fn input_arg(&self) -> Option<String> {
        if let Some(dir) = &self.batch.folder {
            return Some(dir.to_string_lossy().into_owned());
        }
        let doc = self.selected.and_then(|i| self.documents.get(i))?;
        if matches!(doc, Document::Texture { .. }) {
            return None;
        }
        let mut arg = doc.path().to_string_lossy().into_owned();
        if matches!(doc, Document::Package { .. }) {
            arg.push(':');
        }
        Some(arg)
    }

    /// One model only: a render draws a single model, never a folder.
    pub fn model_arg(&self) -> Option<String> {
        match self.selected.and_then(|i| self.documents.get(i))? {
            d @ Document::Model { .. } => Some(d.path().to_string_lossy().into_owned()),
            Document::Package { .. } | Document::Texture { .. } => None,
        }
    }

    /// Another file or folder is the input now: what was found, bundled or
    /// drawn for the last one would read as if it were about this one.
    pub fn drop_stale_export(&mut self) {
        let (input, model) = (self.input_arg(), self.model_arg());
        let x = &mut self.export;
        if x.about.0 != input {
            (x.about.0, x.deps, x.bundled) = (input, None, None);
        }
        if x.about.1 != model {
            (x.about.1, x.shot) = (model, None);
        }
    }
}

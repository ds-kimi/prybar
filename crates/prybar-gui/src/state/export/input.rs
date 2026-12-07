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
}

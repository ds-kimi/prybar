use serde::Serialize;

/// What the import did beyond copying.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ImportReport {
    /// What may not be what the author wants.
    pub warnings: Vec<String>,
    /// What was changed to fit Source.
    pub fixes: Vec<String>,
    /// What was left as it was on purpose, for the author to know.
    pub notes: Vec<String>,
    /// What each skin family is called in the file, when there are
    /// several.
    pub skins: Vec<String>,
    /// How close the model is to each studiomdl limit.
    pub limits: Vec<Usage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Usage {
    pub what: &'static str,
    pub used: usize,
    pub max: usize,
}

impl ImportReport {
    /// Adds a warning once: one cause often repeats per mesh.
    pub(crate) fn warn(&mut self, text: impl Into<String>) {
        let text = text.into();
        // Past this a list helps nobody, and a hostile file could make
        // it (and the search for repeats) grow without end.
        if self.warnings.len() < 200 && !self.warnings.contains(&text) {
            self.warnings.push(text);
        }
    }
}

/// The first few of `names`, for one line of a report.
pub(crate) fn some<S: AsRef<str>>(names: &[S]) -> String {
    let shown: Vec<&str> = names.iter().take(5).map(AsRef::as_ref).collect();
    let more = if names.len() > 5 { ", ..." } else { "" };
    format!("{}{more}", shown.join(", "))
}

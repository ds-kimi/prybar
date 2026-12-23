use prybar_export::qc::ident;

/// `name` as a flex the model gets a rule for. Rules are expressions, in
/// which `-` may read as minus, and `.` or a leading digit as a number.
pub fn spelled(name: &str) -> String {
    let plain = ident(name).replace(['-', '.'], "_");
    match plain.starts_with(|c: char| c.is_ascii_digit()) {
        true => format!("shape_{plain}"),
        false => plain,
    }
}

/// Two names with one key are the same flex, however the file, the QC and
/// another model spell it.
pub fn key(name: &str) -> String {
    spelled(name).to_lowercase()
}

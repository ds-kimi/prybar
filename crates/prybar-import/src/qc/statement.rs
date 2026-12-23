use super::token::Token;

/// One command of a QC with everything up to the next one.
pub struct Statement {
    /// Lower case, with its `$`.
    pub command: String,
    pub words: Vec<Token>,
    /// The folder `$pushd` set.
    pub folder: String,
}

/// The commands of a QC whose includes are already in place. One starts
/// at a bare `$word` outside every brace.
pub fn split(words: Vec<Token>) -> Vec<Statement> {
    let mut out: Vec<Statement> = Vec::new();
    let mut depth = 0usize;
    for token in words {
        let macro_name = token.text.len() > 1 && token.text.ends_with('$');
        if depth == 0 && !token.quoted && token.text.starts_with('$') && !macro_name {
            out.push(Statement {
                command: token.text.to_lowercase(),
                words: Vec::new(),
                folder: String::new(),
            });
            continue;
        }
        if token.is("{") {
            depth += 1;
        } else if token.is("}") {
            depth = depth.saturating_sub(1);
        }
        if let Some(last) = out.last_mut() {
            last.words.push(token);
        }
    }
    placed(out)
}

/// Gives each its folder, which takes `$pushd` and `$popd` out.
fn placed(mut all: Vec<Statement>) -> Vec<Statement> {
    let mut folders: Vec<String> = Vec::new();
    all.retain_mut(|s| {
        s.folder = folders.last().cloned().unwrap_or_default();
        match s.command.as_str() {
            "$pushd" => {
                let word = s.words.first().map_or("", |w| &w.text);
                // Deeper than any path, and it would grow with each.
                if s.folder.len() < 4096 {
                    folders.push(format!("{}/{word}", s.folder));
                }
                false
            }
            "$popd" => {
                folders.pop();
                false
            }
            _ => true,
        }
    });
    all
}

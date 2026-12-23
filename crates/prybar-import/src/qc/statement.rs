use super::token::Token;

/// One command of a QC with everything up to the next one.
pub struct Statement {
    /// Lower case, with its `$`.
    pub command: String,
    pub words: Vec<Token>,
    /// The folder `$pushd` set.
    pub folder: String,
    /// The factor `$scale` set: studiomdl makes files that much larger.
    pub scale: f32,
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
                scale: 1.0,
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

/// Gives each its folder and scale, which takes `$pushd` and `$popd` out.
fn placed(mut all: Vec<Statement>) -> Vec<Statement> {
    let (mut folders, mut scale) = (Vec::<String>::new(), 1.0);
    all.retain_mut(|s| {
        (s.folder, s.scale) = (folders.last().cloned().unwrap_or_default(), scale);
        let word = s.words.first().map_or("", |w| &w.text);
        match s.command.as_str() {
            "$pushd" => {
                folders.extend(pushed(&s.folder, word));
                false
            }
            "$popd" => {
                folders.pop();
                false
            }
            "$scale" => {
                let new = word.parse().ok();
                scale = new.filter(|n| (1e-6..=1e6).contains(n)).unwrap_or(scale);
                false
            }
            _ => true,
        }
    });
    all
}

/// `word` inside `folder`; `None` when that is deeper than any path, as
/// each would make the next longer.
fn pushed(folder: &str, word: &str) -> Option<String> {
    // At the start a `/` would be the root of the disk.
    let path = match folder.is_empty() {
        true => word.to_owned(),
        false => format!("{folder}/{word}"),
    };
    (path.len() < 4096).then_some(path)
}

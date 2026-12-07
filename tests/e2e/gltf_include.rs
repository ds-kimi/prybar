//! The animations a default export must add from `$includemodel` files,
//! read here on their own (from the model's package and the game) so the
//! service's merge is not checked against itself.

use prybar_e2e::expect;
use prybar_mdl::ir::{ModelIr, Sequence};
use prybar_service::model::{ExportedModel, IncludedFile};
use prybar_service::texture::Sources;
use std::collections::HashSet;
use std::path::PathBuf;

type Anims = Vec<(String, u64)>;

/// What a default export keeps of `ir`'s sequences, then of each model
/// the export says it merged whose names are not taken yet, sorted like
/// the glb reader's list.
pub fn with_includes(r: &str, ir: &ModelIr, done: &ExportedModel) -> Result<Anims, String> {
    let game = PathBuf::from(std::env::var_os("PRYBAR_E2E_GAME_DIR").unwrap_or_default());
    let sources = Sources::for_model(r, &[game.join("../sourceengine"), game]);
    let mut want = expect::animations(ir);
    let mut names: HashSet<String> = ir.sequences.iter().map(lower).collect();
    for inc in &done.included {
        want.extend(one(&sources, inc, &mut names)?);
    }
    want.sort();
    Ok(want)
}

fn lower(s: &Sequence) -> String {
    s.name.to_ascii_lowercase()
}

/// The kept animations of one included model whose names are new; the
/// count the export reported for it must match.
fn one(
    sources: &Sources,
    inc: &IncludedFile,
    names: &mut HashSet<String>,
) -> Result<Anims, String> {
    let read = |p: &str| sources.read(p).ok().flatten().map(|f| f.bytes);
    let mdl = read(&inc.path).ok_or(format!("{} not found", inc.path))?;
    let stem = inc.path.strip_suffix(".mdl").unwrap_or(&inc.path);
    let ani = read(&format!("{stem}.ani"));
    let ir = prybar_mdl::parse_with_ani(&mdl, ani.as_deref()).map_err(|e| e.to_string())?;
    let seqs = ir.sequences.iter().filter(|s| names.insert(lower(s)));
    let new: HashSet<String> = seqs.map(|s| s.name.clone()).collect();
    if new.len() != inc.sequences {
        let (n, path, said) = (new.len(), &inc.path, inc.sequences);
        return Err(format!("{path}: {n} new sequences, export says {said}"));
    }
    let keep = |(n, _): &(String, u64)| new.contains(n);
    Ok(expect::animations(&ir).into_iter().filter(keep).collect())
}

//! Finds files by name in everything a configured game can load, without
//! knowing which package holds them. Reads only, keeps no index.

mod addons;
mod collect;
mod places;
mod query;
mod report;
mod search;
mod walk;
mod workshop;

pub use report::{FindReport, Hit, Origin};

use crate::deps::Skipped;
use crate::{Result, ServiceError};
use prybar_tools::config::{Game, Packer};
use query::Query;
use rayon::prelude::*;
use std::path::Path;

pub const DEFAULT_LIMIT: usize = 200;
pub const MAX_LIMIT: usize = 5000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindRequest {
    /// Name of a configured game.
    pub game: String,
    /// Part of a path, or a wildcard over the whole path.
    pub query: String,
    pub ext: Option<String>,
    /// Hits to return, at most [`MAX_LIMIT`]; the total counts them all.
    pub limit: usize,
}

pub fn find(req: &FindRequest) -> Result<FindReport> {
    find_in(&crate::tools::game(&req.game)?, req)
}

/// [`find`] in a game that need not be configured.
pub fn find_in(game: &Game, req: &FindRequest) -> Result<FindReport> {
    let query = Query::new(&req.query, req.ext.as_deref())?;
    if req.limit > MAX_LIMIT {
        return Err(ServiceError::Usage(format!(
            "limit: {} is over {MAX_LIMIT}; narrow the query instead",
            req.limit
        )));
    }
    // Refs must work from any folder.
    let dir =
        std::path::absolute(&game.game_dir).map_err(|e| ServiceError::io(&game.game_dir, e))?;
    let mut skipped = Vec::new();
    let places = places::places(&dir, is_gmod(game), &mut skipped)?;
    let parts = places.par_iter().map(|p| search::search(p, &query));
    let parts: Vec<search::Part> = parts.collect();
    let mut report = collect::collect(&places, parts, req.limit);
    report.game.clone_from(&game.name);
    report.query.clone_from(&req.query);
    report.skipped.extend(skipped);
    report.skipped.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(report)
}

/// The only game that loads GMAs, whatever name the user gave it.
fn is_gmod(game: &Game) -> bool {
    let folder = game.game_dir.file_name();
    game.packer == Some(Packer::Gma) || folder.is_some_and(|n| n.eq_ignore_ascii_case("garrysmod"))
}

/// Why a link inside a place is in `skipped`.
const LINK: &str = "link, not followed";
/// Why a link that names a place is in `skipped`.
const GONE: &str = "link to something that is not there";
const NOT_UNICODE: &str = "name is not valid Unicode";

fn skip(at: &Path, reason: impl std::fmt::Display) -> Skipped {
    Skipped {
        path: at.to_string_lossy().into_owned(),
        reason: reason.to_string(),
    }
}

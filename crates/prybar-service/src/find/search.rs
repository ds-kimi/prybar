use super::places::Place;
use super::walk::walk;
use super::{skip, Query};
use crate::deps::Skipped;
use crate::package::{classify, EntryInfo, Format, Package};
use crate::Result;
use rayon::prelude::*;
use std::path::Path;

#[derive(Debug)]
pub struct Found {
    /// Inner path, with `/`.
    pub path: String,
    pub size: u64,
}

/// What one place gave.
#[derive(Debug, Default)]
pub struct Part {
    pub found: Vec<Found>,
    pub skipped: Vec<Skipped>,
    /// The place itself could not be read.
    pub failed: bool,
}

pub fn search(place: &Place, query: &Query) -> Part {
    let at = &place.container;
    let Some(trees) = &place.trees else {
        return package(at, query).unwrap_or_else(|e| Part {
            skipped: vec![skip(at, e)],
            failed: true,
            ..Part::default()
        });
    };
    let trees = trees.par_iter().map(|t| walk(t, at, query));
    trees.reduce(Part::default, |mut all, part| {
        all.found.extend(part.found);
        all.skipped.extend(part.skipped);
        all
    })
}

fn package(at: &Path, query: &Query) -> Result<Part> {
    let found = entries(at)?
        .into_iter()
        .map(|e| Found {
            path: e.path.replace('\\', "/"),
            size: e.size,
        })
        .filter(|f| query.matches(&f.path));
    Ok(Part {
        found: found.collect(),
        ..Part::default()
    })
}

/// A GMA is read up to its table only: opened as a [`Package`] it is
/// loaded whole, and a game has gigabytes of them.
fn entries(at: &Path) -> Result<Vec<EntryInfo>> {
    if Format::from_path(at) != Some(Format::Gma) {
        return Ok(Package::open(at)?.entries());
    }
    let table = prybar_gma::read_entries(at).map_err(|e| classify::gma(at, e))?;
    let info = |e: prybar_gma::Entry| EntryInfo {
        path: e.path,
        size: e.size,
    };
    Ok(table.into_iter().map(info).collect())
}

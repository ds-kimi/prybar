use super::{Dep, DepFailure, DepOrigin, DepsReport, Kind};
use crate::texture::{Found, Located, Place};
use crate::ServiceError;
use std::collections::HashMap;

/// The list being built; each path appears once, gaining requirers.
#[derive(Default)]
pub(super) struct Walk {
    files: Vec<Dep>,
    index: HashMap<String, usize>,
    pub models: Vec<String>,
    pub notes: Vec<String>,
}

impl Walk {
    /// Records `dep`; a path met again only gains a requirer. `true`
    /// when the path is new, so callers walk what it needs only once:
    /// that also stops include cycles.
    pub fn add(&mut self, dep: Dep) -> bool {
        if let Some(&i) = self.index.get(&dep.path) {
            let old = &mut self.files[i];
            for by in dep.required_by {
                if !old.required_by.contains(&by) && by != old.path {
                    old.required_by.push(by);
                }
            }
            return false;
        }
        self.index.insert(dep.path.clone(), self.files.len());
        self.files.push(dep);
        true
    }

    pub fn finish(self, searched: Vec<String>, errors: Vec<(String, ServiceError)>) -> DepsReport {
        let missing = self
            .files
            .iter()
            .filter(|d| d.origin == DepOrigin::Missing)
            .map(|d| d.path.clone())
            .collect();
        let failures = errors
            .into_iter()
            .map(|(model, e)| DepFailure {
                model,
                error: e.to_string(),
            })
            .collect();
        DepsReport {
            models: self.models,
            files: self.files,
            missing,
            searched,
            failures,
            notes: self.notes,
        }
    }
}

impl Dep {
    /// A file at `path` found at `at` (missing when `None`), needed by `by`.
    pub(super) fn at(kind: Kind, path: &str, at: Option<Located>, by: Option<&str>) -> Dep {
        let origin = match at.as_ref().map(|l| l.place) {
            Some(Place::Loose) => DepOrigin::Loose,
            Some(Place::Package) => DepOrigin::Package,
            Some(Place::GameFolder) => DepOrigin::GameFolder,
            Some(Place::GameVpk) => DepOrigin::GameVpk,
            None => DepOrigin::Missing,
        };
        Dep {
            kind,
            path: path.to_owned(),
            origin,
            found_in: at.as_ref().map(|l| l.location.clone()),
            required_by: by.map(str::to_owned).into_iter().collect(),
            tried: Vec::new(),
            file: at.map(|l| l.file),
        }
    }
}

/// Where a file that was read came from.
pub(super) fn located(f: &Found) -> Located {
    Located {
        location: f.location.clone(),
        place: f.place,
        file: f.file.clone(),
    }
}

use super::{Found, Located, Sources, Src};
use crate::Result;

impl Sources {
    /// First root holding `path` (already normalized, `/`-separated).
    pub fn read(&self, path: &str) -> Result<Option<Found>> {
        for root in &self.roots {
            let (bytes, file) = match &root.src {
                Src::Folder(dir) => {
                    let file = super::super::roots::file(dir, path);
                    match file.and_then(|f| std::fs::read(&f).ok().map(|b| (b, f))) {
                        Some(found) => found,
                        None => continue,
                    }
                }
                Src::Package(p) => match p.read(path)? {
                    Some(b) => (b, p.path().to_path_buf()),
                    None => continue,
                },
            };
            return Ok(Some(Found {
                bytes,
                location: root.label.clone(),
                place: root.place,
                file,
            }));
        }
        Ok(None)
    }

    /// Where `path` is without reading it.
    pub fn locate(&self, path: &str) -> Option<Located> {
        self.roots.iter().find_map(|root| {
            let file = match &root.src {
                Src::Folder(dir) => super::super::roots::file(dir, path)?,
                Src::Package(p) => p.contains(path).then(|| p.path().to_path_buf())?,
            };
            Some(Located {
                location: root.label.clone(),
                place: root.place,
                file,
            })
        })
    }

    /// Labels of every root, for "looked in" messages.
    pub fn describe(&self) -> Vec<String> {
        self.roots.iter().map(|r| r.label.clone()).collect()
    }
}

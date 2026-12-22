// limits: allow fns -- one type; its count of bytes is private to these steps
use std::collections::HashMap;

use crate::read::{load, Doc, Files, Image, MAX_BYTES};

/// An image file the materials use.
#[derive(Debug, Clone)]
pub struct Picture {
    /// What to call it in a message.
    pub name: String,
    /// The bytes of the PNG or JPEG, or why there are none.
    pub data: Result<Vec<u8>, String>,
}

/// The images asked for, each read once.
pub struct Images<'a> {
    pub doc: &'a Doc,
    pub files: &'a mut dyn Files,
    /// By texture source; `None` is a texture without a readable image.
    known: HashMap<Option<usize>, usize>,
    pub list: Vec<Picture>,
    /// Bytes read so far: many images may name the same large data.
    total: usize,
}

impl<'a> Images<'a> {
    pub fn new(doc: &'a Doc, files: &'a mut dyn Files) -> Self {
        Images {
            doc,
            files,
            known: HashMap::new(),
            list: Vec::new(),
            total: 0,
        }
    }

    /// The place in `list` of image `source`. A missing one is listed
    /// too: a picture is no reason to refuse a model.
    pub fn get(&mut self, source: Option<usize>) -> usize {
        if let Some(&at) = self.known.get(&source) {
            return at;
        }
        let image = source.and_then(|i| self.doc.gltf.images.get(i));
        let picture = match image {
            Some(image) => Picture {
                name: name(image, source.unwrap_or(0)),
                data: self.read(image),
            },
            None => Picture {
                name: "a texture".into(),
                data: Err("it has no PNG or JPEG image (WebP and KTX2 are not read)".into()),
            },
        };
        self.list.push(picture);
        self.known.insert(source, self.list.len() - 1);
        self.list.len() - 1
    }

    fn read(&mut self, image: &Image) -> Result<Vec<u8>, String> {
        let data = match (&image.uri, image.buffer_view) {
            (Some(uri), _) => load(uri, self.files).map_err(|e| e.to_string())?,
            (None, Some(view)) => {
                let bytes = self.doc.view(view);
                let bytes = bytes.ok_or("its data is outside the file")?;
                // Counted before the copy.
                self.spend(bytes.len())?;
                return Ok(bytes.to_vec());
            }
            _ => return Err("the file gives no data for it".into()),
        };
        self.spend(data.len())?;
        Ok(data)
    }

    /// Counts an image of `size` bytes, unless it is too much.
    fn spend(&mut self, size: usize) -> Result<(), String> {
        let total = self.total.saturating_add(size);
        if total > MAX_BYTES {
            return Err(format!("the images are over {} MiB", MAX_BYTES >> 20));
        }
        self.total = total;
        Ok(())
    }
}

fn name(image: &Image, index: usize) -> String {
    let file = image.uri.as_deref().filter(|u| !u.starts_with("data:"));
    let named = Some(image.name.as_str()).filter(|n| !n.is_empty());
    let name = named.or(file).map(|n| n.chars().take(80).collect());
    name.unwrap_or_else(|| format!("image {index}"))
}

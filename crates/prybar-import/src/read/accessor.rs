use std::cmp::Ordering;

use super::component::Component;
use super::dense::{Dense, Layout};
use super::{json, Doc};
use crate::Error;

/// One accessor, read element by element straight from the buffer, so a
/// file that points a thousand meshes at the same data costs nothing
/// until its triangles are walked.
#[derive(Debug)]
pub struct Accessor<'a> {
    pub count: usize,
    /// `None` when the file gives no data: every element is zero.
    dense: Option<Dense<'a>>,
    /// Which elements are replaced, and by what.
    sparse: Option<(Dense<'a>, Dense<'a>)>,
}

impl<'a> Accessor<'a> {
    /// Accessor `index`, which must be of type `kind` (`"VEC3"`).
    pub fn open(doc: &'a Doc, index: usize, kind: &str) -> Result<Self, Error> {
        let bad = |why: &str| Error::Invalid(format!("Accessor {index} {why}"));
        let acc = doc.gltf.accessors.get(index);
        let acc = acc.ok_or_else(|| bad("does not exist"))?;
        if acc.kind != kind {
            return Err(bad(&format!("is {:?}, expected {kind}", acc.kind)));
        }
        let layout = layout(acc).ok_or_else(|| bad("has an unsupported number format"))?;
        let outside = || bad("reaches past the end of its data");
        let dense = match acc.buffer_view {
            Some(view) => {
                let at = (view, acc.byte_offset);
                Some(Dense::new(doc, at, acc.count, layout).ok_or_else(outside)?)
            }
            None => None,
        };
        let mut out = Accessor {
            count: acc.count,
            dense,
            sparse: None,
        };
        if let Some(s) = &acc.sparse {
            out.sparse(doc, s, layout).ok_or_else(outside)?;
        }
        Ok(out)
    }

    fn sparse(&mut self, doc: &'a Doc, s: &json::Sparse, layout: Layout) -> Option<()> {
        let at = (s.values.buffer_view, s.values.byte_offset);
        let values = Dense::new(doc, at, s.count, layout)?;
        let layout = Layout {
            component: Component::new(s.indices.component_type)?,
            width: 1,
            normalized: false,
        };
        let at = (s.indices.buffer_view, s.indices.byte_offset);
        self.sparse = Some((Dense::new(doc, at, s.count, layout)?, values));
        Some(())
    }

    /// Element `i`, unused places zero; `None` past the end.
    pub fn get(&self, i: usize) -> Option<[f64; 16]> {
        if i >= self.count {
            return None;
        }
        if let Some((indices, values)) = &self.sparse {
            // glTF wants them ascending, so they are searched in place;
            // a file that breaks that only misses replacements.
            let (mut low, mut high) = (0, indices.count);
            while low < high {
                let middle = low + (high - low) / 2;
                match (indices.get(middle)?[0] as usize).cmp(&i) {
                    Ordering::Less => low = middle + 1,
                    Ordering::Equal => return values.get(middle),
                    Ordering::Greater => high = middle,
                }
            }
        }
        self.dense.as_ref().map_or(Some([0.0; 16]), |d| d.get(i))
    }
}

fn layout(acc: &json::Accessor) -> Option<Layout> {
    let component = Component::new(acc.component_type)?;
    let width = match acc.kind.as_str() {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        // Columns of smaller numbers are padded; nothing prybar reads
        // allows them.
        "MAT4" if component == Component::F32 => 16,
        _ => return None,
    };
    Some(Layout {
        component,
        width,
        normalized: acc.normalized,
    })
}

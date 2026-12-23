use super::component::Component;
use super::{json, Doc};

/// `count` elements at a fixed stride, checked to lie inside the buffer.
#[derive(Debug, Clone, Copy)]
pub struct Dense<'a> {
    bytes: &'a [u8],
    stride: usize,
    pub count: usize,
    layout: Layout,
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub component: Component,
    pub width: usize,
    pub normalized: bool,
}

impl Layout {
    /// `None` for a number format glTF does not have.
    pub fn of(acc: &json::Accessor) -> Option<Self> {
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
}

impl<'a> Dense<'a> {
    /// `None` when any element would fall outside its view or buffer.
    pub fn new(
        doc: &'a Doc,
        (view, offset): (usize, usize),
        count: usize,
        layout: Layout,
    ) -> Option<Self> {
        let view = doc.gltf.buffer_views.get(view)?;
        let end = view.byte_offset.checked_add(view.byte_length)?;
        let bytes = doc.buffers.get(view.buffer)?.get(view.byte_offset..end)?;
        let bytes = bytes.get(offset..)?;
        let size = layout.component.size() * layout.width;
        let stride = view.byte_stride.unwrap_or(size);
        let last = count.saturating_sub(1).checked_mul(stride)?;
        let fits = count == 0 || last.checked_add(size)? <= bytes.len();
        // A stride below the element size would let a tiny buffer claim
        // any number of elements.
        (stride >= size && fits).then_some(Dense {
            bytes,
            stride,
            count,
            layout,
        })
    }

    /// Element `i`, unused places zero.
    pub fn get(&self, i: usize) -> Option<[f64; 16]> {
        if i >= self.count {
            return None;
        }
        let size = self.layout.component.size();
        let item = self.bytes.get(i * self.stride..)?;
        let mut out = [0.0; 16];
        for (k, slot) in out.iter_mut().take(self.layout.width).enumerate() {
            let number = item.get(k * size..(k + 1) * size)?;
            *slot = self.layout.component.read(number, self.layout.normalized);
        }
        Some(out)
    }
}

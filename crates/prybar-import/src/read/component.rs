/// How one number of an accessor is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    I8,
    U8,
    I16,
    U16,
    U32,
    F32,
}

impl Component {
    pub fn new(code: u32) -> Option<Self> {
        Some(match code {
            5120 => Component::I8,
            5121 => Component::U8,
            5122 => Component::I16,
            5123 => Component::U16,
            5125 => Component::U32,
            5126 => Component::F32,
            _ => return None,
        })
    }

    pub fn size(self) -> usize {
        match self {
            Component::I8 | Component::U8 => 1,
            Component::I16 | Component::U16 => 2,
            Component::U32 | Component::F32 => 4,
        }
    }

    /// The number in `bytes` ([`Component::size`] of them; missing ones
    /// read as zero). `normalized` maps an integer to 0..1 or -1..1.
    pub fn read(self, bytes: &[u8], normalized: bool) -> f64 {
        let mut b = [0u8; 4];
        b.iter_mut().zip(bytes).for_each(|(to, from)| *to = *from);
        let (value, top) = match self {
            Component::I8 => (f64::from(b[0] as i8), 127.0),
            Component::U8 => (f64::from(b[0]), 255.0),
            Component::I16 => (f64::from(i16::from_le_bytes([b[0], b[1]])), 32767.0),
            Component::U16 => (f64::from(u16::from_le_bytes([b[0], b[1]])), 65535.0),
            Component::U32 => (f64::from(u32::from_le_bytes(b)), f64::from(u32::MAX)),
            Component::F32 => return f64::from(f32::from_le_bytes(b)),
        };
        if normalized {
            // The lowest signed value is one step past -1.
            (value / top).max(-1.0)
        } else {
            value
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_are_normalized_as_gltf_says() {
        assert_eq!(Component::U8.read(&[255], true), 1.0);
        assert_eq!(Component::I8.read(&[0x80], true), -1.0);
        assert_eq!(Component::I16.read(&[0xff, 0x7f], true), 1.0);
        assert_eq!(Component::U16.read(&[1, 1], false), 257.0);
        let big = Component::U32.read(&u32::MAX.to_le_bytes(), false);
        assert_eq!(big, f64::from(u32::MAX));
    }
}

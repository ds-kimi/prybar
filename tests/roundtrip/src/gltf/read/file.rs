use serde_json::Value;

/// A `.glb`: its JSON and the binary buffer the accessors point into.
pub struct Glb {
    pub json: Value,
    pub bin: Vec<u8>,
}

impl Glb {
    pub fn read(path: &std::path::Path) -> Result<Self, String> {
        let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let bad = || format!("{}: not a .glb", path.display());
        let (json, next) = chunk(&raw, 12).ok_or_else(bad)?;
        let json = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        let bin = chunk(&raw, next).map_or(Vec::new(), |(b, _)| b.to_vec());
        Ok(Self { json, bin })
    }

    /// The top-level array `key`; empty when the file has none.
    pub fn list(&self, key: &str) -> &[Value] {
        self.json[key].as_array().map_or(&[], Vec::as_slice)
    }
}

/// A JSON number used as an index, count or offset.
pub fn at(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|v| usize::try_from(v).ok())
}

/// The chunk at `from` and where the next one starts.
fn chunk(raw: &[u8], from: usize) -> Option<(&[u8], usize)> {
    let len = raw.get(from..from + 4)?.try_into().ok()?;
    let end = from + 8 + usize::try_from(u32::from_le_bytes(len)).ok()?;
    Some((raw.get(from + 8..end)?, end))
}

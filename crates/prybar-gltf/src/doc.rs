use serde_json::Value;

/// A finished glTF: the JSON part and the single binary buffer it points
/// into. Write it as one `.glb` or as `.gltf` + `.bin`.
#[derive(Debug, Clone)]
pub struct Document {
    pub json: Value,
    pub bin: Vec<u8>,
}

const GLB_MAGIC: &[u8; 4] = b"glTF";
const CHUNK_JSON: &[u8; 4] = b"JSON";
const CHUNK_BIN: &[u8; 4] = b"BIN\0";

impl Document {
    /// The binary container. Fails only past GLB's 4 GiB length field.
    pub fn glb(&self) -> Result<Vec<u8>, String> {
        let mut json = self.json.to_string().into_bytes();
        // Chunks must end on 4 bytes: JSON pads with spaces, BIN with zeros.
        json.resize(json.len().next_multiple_of(4), b' ');
        let bin_len = self.bin.len().next_multiple_of(4);
        let bin_chunk = if self.bin.is_empty() { 0 } else { 8 + bin_len };
        let total = 12 + 8 + json.len() + bin_chunk;
        let too_big = || "The model is too large for a .glb (over 4 GiB)".to_string();
        let total32 = u32::try_from(total).map_err(|_| too_big())?;
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(GLB_MAGIC);
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&total32.to_le_bytes());
        chunk(&mut out, CHUNK_JSON, &json);
        if !self.bin.is_empty() {
            let mut bin = self.bin.clone();
            bin.resize(bin_len, 0);
            chunk(&mut out, CHUNK_BIN, &bin);
        }
        Ok(out)
    }

    /// The `.gltf` text, its buffer pointing at the file `bin_name` next
    /// to it (percent-encoded, as glTF wants a URI). Write
    /// [`Document::bin`] there.
    pub fn gltf(&self, bin_name: &str) -> String {
        let mut json = self.json.clone();
        if let Some(Value::Object(buf)) = json.pointer_mut("/buffers/0") {
            buf.insert("uri".into(), encode(bin_name).into());
        }
        serde_json::to_string_pretty(&json).unwrap_or_default()
    }
}

/// RFC 3986 percent-encoding of everything but unreserved characters.
fn encode(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    // Callers already checked that the whole file fits in u32.
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
}

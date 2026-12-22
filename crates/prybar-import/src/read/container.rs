use crate::Error;

const JSON: u32 = u32::from_le_bytes(*b"JSON");
const BIN: u32 = u32::from_le_bytes(*b"BIN\0");

/// The JSON of a `.glb` or `.gltf`, and the binary chunk of the former.
pub fn split(data: &[u8]) -> Result<(&[u8], Option<&[u8]>), Error> {
    if !data.starts_with(b"glTF") {
        // Some editors start text files with a byte order mark.
        return Ok((data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data), None));
    }
    let version = word(data, 4);
    if version != Some(2) {
        let shown = version.map_or("none".into(), |v| v.to_string());
        let why = format!("GLB version {shown} is not supported, export glTF 2.0");
        return Err(Error::Invalid(why));
    }
    let cut = || Error::invalid("The .glb is cut short or damaged");
    let (kind, json, next) = chunk(data, 12).ok_or_else(cut)?;
    if kind != JSON {
        return Err(cut());
    }
    if data.len() <= next {
        return Ok((json, None));
    }
    let (kind, bin, _) = chunk(data, next).ok_or_else(cut)?;
    Ok((json, (kind == BIN).then_some(bin)))
}

fn word(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

/// The kind and bytes of the chunk at `at`, and where the next starts.
fn chunk(data: &[u8], at: usize) -> Option<(u32, &[u8], usize)> {
    let len = usize::try_from(word(data, at)?).ok()?;
    let end = at.checked_add(8)?.checked_add(len)?;
    Some((word(data, at + 4)?, data.get(at + 8..end)?, end))
}

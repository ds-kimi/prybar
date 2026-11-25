use crate::{Result, ServiceError};

/// `transparent` (or empty) gives `None`; `#rrggbb` and `#rrggbbaa`
/// give an opaque or translucent background.
pub fn background(text: &str) -> Result<Option<[u8; 4]>> {
    let t = text.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("transparent") {
        return Ok(None);
    }
    let bad = || {
        ServiceError::Usage(format!(
            "background `{t}`: use transparent, #rrggbb or #rrggbbaa"
        ))
    };
    let hex = t
        .strip_prefix('#')
        .filter(|h| h.is_ascii())
        .ok_or_else(bad)?;
    if (hex.len() != 6 && hex.len() != 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let mut rgba = [255u8; 4];
    for (i, slot) in rgba.iter_mut().enumerate().take(hex.len() / 2) {
        *slot = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| bad())?;
    }
    Ok(Some(rgba))
}

//! The last line of an example tells whether it was changed by hand since.

const MARK: &str = "-- prybar ";

/// `text` with its own check sum under it.
pub fn stamped(text: &str) -> String {
    format!("{text}{MARK}{:016x}\n", sum(text.as_bytes()))
}

/// Still as it was written here, by this version or another.
pub fn untouched(old: &[u8]) -> bool {
    let old = String::from_utf8_lossy(old);
    let found = old.rsplit_once(MARK);
    found.is_some_and(|(body, end)| end == format!("{:016x}\n", sum(body.as_bytes())))
}

/// FNV-1a.
fn sum(bytes: &[u8]) -> u64 {
    let step = |h: u64, b: &u8| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, step)
}

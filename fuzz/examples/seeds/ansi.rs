use prybar_io::Writer;

/// Names in an ANSI code page and no CRC, as old and third-party packers
/// write them.
pub fn gma() -> Vec<u8> {
    let mut w = Writer::new();
    w.put_bytes(b"GMAD").put(3u8).put(0u64).put(0u64).put(0u8);
    w.put_bytes(b"caf\xe9\0{}\0a\0").put(1i32);
    w.put(1u32).put_bytes(b"lua/\xe9.lua\0").put(2i64).put(0u32);
    w.put(0u32).put_bytes(b"hi").put(0u32);
    w.into_inner()
}

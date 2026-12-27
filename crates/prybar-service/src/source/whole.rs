use super::ModelRef;
use std::io::Read;
use std::path::Path;

/// A bare `addon.gma` or `pak_dir.vpk` names the whole package, so batch
/// commands take an addon as it is. A VPK data archive (`pak01_000.vpk`,
/// the `_NNN` name Valve's tools give only those) has no directory, so it
/// stays a path and gets the usual "no .mdl matches", sibling or not. An
/// addon someone called `weapons_357.vpk` has one.
pub fn whole_package(parsed: ModelRef) -> ModelRef {
    let ModelRef::Path(path) = parsed else {
        return parsed;
    };
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let is_package = ["vpk", "gma", "apk", "hfs"]
        .iter()
        .any(|p| ext.eq_ignore_ascii_case(p));
    let file_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let data_archive = ext.eq_ignore_ascii_case("vpk")
        && (file_stem.rsplit_once('_'))
            .is_some_and(|(_, n)| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()))
        && !has_directory(&path);
    match is_package && !data_archive && path.is_file() {
        true => ModelRef::Packed {
            package: path,
            inner: String::new(),
        },
        false => ModelRef::Path(path),
    }
}

/// Whether a VPK starts with the signature of a directory.
fn has_directory(vpk: &Path) -> bool {
    let mut magic = [0; 4];
    let read = std::fs::File::open(vpk).and_then(|mut f| f.read_exact(&mut magic));
    read.is_ok() && u32::from_le_bytes(magic) == 0x55aa_1234
}

use prybar_service::texture::{edit_vtf_flags, flag_names, FlagEdit};
use prybar_service::ExitCode;
use prybar_vtf::{EncodeOptions, Header, OutFormat};

fn edit(set: &[&str], clear: &[&str]) -> FlagEdit {
    let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
    FlagEdit {
        set: own(set),
        clear: own(clear),
    }
}

#[test]
fn flags_by_name_or_number() {
    let e = edit(&["NOLOD", "clamp-s", "0x8", "1"], &["point_sample"]);
    assert_eq!(e.apply(0x2000).unwrap(), 0x2000 | 0x200 | 0x4 | 0x8);
    let err = edit(&["shiny"], &[]).apply(0).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::Usage);
    assert!(err.to_string().contains("no_lod"), "{err}");
    assert_eq!(flag_names(0x1000 | 0x100000), ["one_bit_alpha", "0x100000"]);
}

#[test]
fn flag_edit_keeps_the_payload() {
    let tmp = tempfile::tempdir().unwrap();
    let img = prybar_vtf::Image {
        width: 4,
        height: 4,
        rgba: (0..64).map(|i| i as u8 * 3).collect(),
    };
    let bytes = prybar_vtf::encode(&img, &EncodeOptions::new(OutFormat::Dxt5)).unwrap();
    let file = tmp.path().join("a.vtf");
    std::fs::write(&file, &bytes).unwrap();
    let out = tmp.path().join("b.vtf");
    let r = edit_vtf_flags(&file, &edit(&["no_lod"], &[]), Some(&out)).unwrap();
    assert_eq!((r.before, r.after), (0x2000, 0x2200));
    let edited = std::fs::read(&out).unwrap();
    assert_eq!(Header::parse(&edited).unwrap().flags, 0x2200);
    assert_eq!(edited[..20], bytes[..20]);
    assert_eq!(edited[24..], bytes[24..]);
    assert_eq!(std::fs::read(&file).unwrap(), bytes, "source untouched");
    let err = edit_vtf_flags(&file, &edit(&["envmap"], &[]), None).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::InvalidInput);
}

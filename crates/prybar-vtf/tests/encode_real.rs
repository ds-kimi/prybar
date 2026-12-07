//! Re-encodes real game VTFs with the "like" template and checks the
//! header fields match the original. Game files are never committed:
//! point `PRYBAR_VTF_REAL` at a local folder of extracted `.vtf` files.

use prybar_vtf::{encode, EncodeOptions, Error, OutFormat, Vtf};

#[test]
#[ignore = "needs PRYBAR_VTF_REAL with real game textures"]
fn like_reproduces_real_headers() {
    let dir = std::env::var_os("PRYBAR_VTF_REAL").expect("PRYBAR_VTF_REAL");
    let mut same = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let Ok(original) = Vtf::parse(std::fs::read(&path).unwrap()) else {
            continue;
        };
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        match EncodeOptions::like(&original.header) {
            Ok(opts) => same += check(&name, &original, &opts),
            Err(Error::NotReencodable(kind)) => println!("{name}: {kind}, flags-only"),
            Err(e) => panic!("{name}: {e}"),
        }
    }
    println!("{same} files with identical header fields");
    assert!(same >= 5);
}

/// 1 when version, format, flags, size and mip count all match.
fn check(name: &str, original: &Vtf, opts: &EncodeOptions) -> usize {
    let Ok(img) = original.decode(0) else {
        println!("{name}: format not decoded, skipped");
        return 0;
    };
    let h = &original.header;
    let new = Vtf::parse(encode(&img, opts).unwrap()).unwrap().header;
    let fields =
        |h: &prybar_vtf::Header| (h.minor, h.format_id, h.flags, h.width, h.height, h.mips);
    let exact = OutFormat::closest(h.format_id).id() == h.format_id && h.minor >= 2;
    println!("{name}: {:?} -> {:?}", fields(h), fields(&new));
    if exact {
        assert_eq!(fields(h), fields(&new), "{name}");
    }
    usize::from(exact)
}

use super::{value, value_in, Block};

#[test]
fn vectors_and_conditions_keep_pairs_aligned() {
    let vmt = r#""VertexLitGeneric"{
        "$envmaptint" "[.3 .3 .3]"
        $color [1 1 1]
        "$basetexture" "m/a_360" [$X360]
        "$basetexture" "m/a" [!$X360 && !$PS3]
        "$bumpmap" "m/a_n" [$WIN32 || $X360]
        $nocull 1// trailing comment
        $translucent 0}"#;
    assert_eq!(value(vmt, "$basetexture").as_deref(), Some("m/a"));
    assert_eq!(value(vmt, "$bumpmap").as_deref(), Some("m/a_n"));
    assert_eq!(value(vmt, "$envmaptint").as_deref(), Some("[.3 .3 .3]"));
    assert_eq!(value(vmt, "$color").as_deref(), Some("[1 1 1]"));
    assert_eq!(value(vmt, "$nocull").as_deref(), Some("1"));
    assert_eq!(value(vmt, "$translucent").as_deref(), Some("0"));
}

#[test]
fn patch_blocks_are_told_apart() {
    let patch = "patch { include m/base insert { $translucent 1 } replace { $nocull 1 } }";
    assert_eq!(value(patch, "include").as_deref(), Some("m/base"));
    let insert = Block::Named("insert");
    assert_eq!(
        value_in(patch, "$translucent", insert).as_deref(),
        Some("1")
    );
    assert_eq!(value_in(patch, "$nocull", insert), None);
    let replace = Block::Named("replace");
    assert_eq!(value_in(patch, "$nocull", replace).as_deref(), Some("1"));
    let gated = "patch { include m/a insert [$WIN32] { $a 1 } replace [$X360] { $b 1 } }";
    assert_eq!(value_in(gated, "$a", insert).as_deref(), Some("1"));
    assert_eq!(value_in(gated, "$b", replace), None);
    assert!(super::is_patch(gated) && !super::is_patch("x { include m/a }"));
    let ranked = "\u{feff}x { $b m/root \"<dx90\" { $b m/low } \">=dx90_20b\" { $b m/high } \
        Proxies { p { $b m/proxy } } }";
    assert_eq!(value(ranked, "$b").as_deref(), Some("m/high"));
    assert_eq!(value("x { Proxies { $b 1 } }", "$b"), None);
    let gpu = "x { $b m/low \"GPU >= 2\" { $b m/high } }";
    assert_eq!(value(gpu, "$b").as_deref(), Some("m/high"));
    let deep = "patch { include m/a replace { \"GPU<2\" { $c 1 } } }";
    assert_eq!(value_in(deep, "$c", replace), None);
    assert!(super::is_patch("\u{feff}patch { }"));
}

#[test]
fn stray_braces_conditions_and_flag_values() {
    let patch = "patch { include m/base insert { { } $translucent 1 } }";
    let insert = Block::Named("insert");
    assert_eq!(
        value_in(patch, "$translucent", insert).as_deref(),
        Some("1")
    );
    let stuck = "x { $basetexture m/a_360[$X360] $basetexture m/a }";
    assert_eq!(value(stuck, "$basetexture").as_deref(), Some("m/a"));
    assert!(super::truthy(" 1 ") && super::truthy("1.5") && !super::truthy("0.5"));
    assert!(!super::truthy("0.0") && !super::truthy("") && !super::truthy("yes"));
    assert_eq!(super::super::normalize("../../x/./c:/y.vtf"), "x/y");
    assert_eq!(super::super::normalize("a/b/../c"), "a/c");
    let fallback = "x { \"<dx90\" { $basetexture m/low } $basetexture m/high }";
    assert_eq!(value(fallback, "$basetexture").as_deref(), Some("m/high"));
}

#[test]
fn patches_insert_always_and_replace_existing_keys_after_every_insert() {
    let base = "x { $basetexture m/a $translucent 1 }".to_owned();
    let patch = "patch { include m/x insert { $translucent 0 $nocull 1 } \
        replace { $basetexture m/b $bumpmap m/n $nocull 0 } }"
        .to_owned();
    let chain = [patch, base];
    let get = |k| crate::texture::patch::get(&chain, k);
    assert_eq!(get("$basetexture").as_deref(), Some("m/b"));
    assert_eq!(get("$translucent").as_deref(), Some("0"));
    assert_eq!(get("$nocull").as_deref(), Some("0"));
    assert_eq!(get("$bumpmap"), None);
    let nested = [
        "patch { include m/i insert { $basetexture m/a } }".to_owned(),
        "patch { include m/b replace { $basetexture m/b } }".to_owned(),
        "x { $basetexture m/c }".to_owned(),
    ];
    assert_eq!(
        crate::texture::patch::get(&nested, "$basetexture").as_deref(),
        Some("m/b")
    );
    // A key only in a block for old hardware is not there on PC.
    let chain = [
        "patch { include m/x replace { $detail m/d } }".to_owned(),
        "x { \"<dx90\" { $detail m/low } }".to_owned(),
    ];
    assert_eq!(
        crate::texture::patch::get(&chain, "$detail").as_deref(),
        None
    );
}

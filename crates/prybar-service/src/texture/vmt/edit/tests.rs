use super::set;
use crate::texture::vmt::{value, value_in, Block};

#[test]
fn set_keeps_every_other_byte() {
    let vmt = "\"VertexLitGeneric\"\r\n{\r\n\t// keep me\r\n\t\"$BaseTexture\" \"Models/Old\" // why\r\n\t$bumpmap models/old_n\r\n\t$color \"[1 1 1]\"\r\n}\r\n";
    let out = set(vmt, "$basetexture", Some("models/new")).unwrap();
    assert_eq!(out, vmt.replace("Models/Old", "models/new"));
    // A bare value stays bare, and gains quotes only when it must.
    let out = set(vmt, "$bumpmap", Some("models/new_n")).unwrap();
    assert_eq!(out, vmt.replace("models/old_n", "models/new_n"));
    let out = set(vmt, "$bumpmap", Some("a b")).unwrap();
    assert!(out.contains("\t$bumpmap \"a b\"\r\n"));
    // Added keys go on their own line, with the file's indent and CRLF.
    let out = set(vmt, "$phong", Some("1")).unwrap();
    assert!(
        out.ends_with("\t$color \"[1 1 1]\"\r\n\t\"$phong\" \"1\"\r\n}\r\n"),
        "{out}"
    );
    assert_eq!(value(&out, "$phong").as_deref(), Some("1"));
    // Removing drops the whole line and nothing else.
    let out = set(vmt, "$bumpmap", None).unwrap();
    assert_eq!(out, vmt.replace("\t$bumpmap models/old_n\r\n", ""));
    // A key with a comment after it keeps the comment.
    let out = set(vmt, "$basetexture", None).unwrap();
    assert!(out.contains("\t // why\r\n"), "{out}");
    assert_eq!(value(&out, "$basetexture"), None);
}

#[test]
fn inline_blocks_conditions_and_hardware_blocks() {
    let vmt = "VertexLitGeneric{ $basetexture a [$WIN32] $basetexture x [$X360] }";
    let out = set(vmt, "$basetexture", Some("b")).unwrap();
    assert_eq!(
        out,
        "VertexLitGeneric{ $basetexture b [$WIN32] $basetexture x [$X360] }"
    );
    let out = set(vmt, "$nocull", Some("1")).unwrap();
    assert_eq!(
        out,
        "VertexLitGeneric{ $basetexture a [$WIN32] $basetexture x [$X360] \"$nocull\" \"1\" }"
    );
    let out = set(vmt, "$basetexture", None).unwrap();
    assert_eq!(out, "VertexLitGeneric{  $basetexture x [$X360] }");
    // The engine reads the `>=dx90` value, so that is the one edited.
    let hw =
        "LightmappedGeneric\n{\n\t$basetexture a\n\t\">=dx90\"\n\t{\n\t\t$basetexture b\n\t}\n}\n";
    let out = set(hw, "$basetexture", Some("c")).unwrap();
    assert_eq!(out, hw.replace("$basetexture b", "$basetexture c"));
    assert_eq!(value(&out, "$basetexture").as_deref(), Some("c"));
}

#[test]
fn patch_materials_edit_insert_and_replace() {
    let patch = "patch\n{\n\tinclude \"materials/m/base.vmt\"\n\treplace\n\t{\n\t\t$color \"[1 0 0]\"\n\t}\n}\n";
    // A replaced key is edited where it is; a new one gets an insert block.
    let out = set(patch, "$color", Some("[0 1 0]")).unwrap();
    assert_eq!(out, patch.replace("[1 0 0]", "[0 1 0]"));
    let out = set(patch, "$basetexture", Some("m/skin2")).unwrap();
    assert!(
        out.ends_with("\t}\n\tinsert\n\t{\n\t\t\"$basetexture\" \"m/skin2\"\n\t}\n}\n"),
        "{out}"
    );
    let insert = Block::Named("insert");
    assert_eq!(
        value_in(&out, "$basetexture", insert).as_deref(),
        Some("m/skin2")
    );
    assert_eq!(
        value(&out, "include").as_deref(),
        Some("materials/m/base.vmt")
    );
    // Editing again lands in the insert block just made.
    let again = set(&out, "$basetexture", Some("m/skin3")).unwrap();
    assert_eq!(again, out.replace("m/skin2", "m/skin3"));
    let gone = set(&again, "$color", None).unwrap();
    assert_eq!(value_in(&gone, "$color", Block::Named("replace")), None);
}

#[test]
fn bad_keys_values_and_texts_are_errors() {
    let vmt = "VertexLitGeneric { $a 1 }";
    assert!(set(vmt, "$a", Some("say \"hi\"")).is_err());
    assert!(set(vmt, "$a", Some("two\nlines")).is_err());
    assert!(set(vmt, "", Some("1")).is_err());
    assert!(set(vmt, "$a b", Some("1")).is_err());
    assert!(set("just words", "$a", Some("1")).is_err());
    assert!(set("", "$a", Some("1")).is_err());
    // Removing a key that is not there changes nothing.
    assert_eq!(set(vmt, "$b", None).unwrap(), vmt);
    // An empty value is written quoted so it still parses as a pair.
    let out = set(vmt, "$a", Some("")).unwrap();
    assert_eq!(out, "VertexLitGeneric { $a \"\" }");
    assert_eq!(value(&out, "$a").as_deref(), Some(""));
}

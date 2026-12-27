//! The `.phy` text a decompile has to say again, checked against what
//! GMod's studiomdl writes for it.

use prybar_export::qc::{qc_files, Names, QcOptions};
use prybar_mdl::ir::KvBlock;

fn block(name: &str, pairs: &[(&str, &str)]) -> KvBlock {
    let pairs = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string()));
    KvBlock {
        name: name.into(),
        pairs: pairs.collect(),
    }
}

/// The QC of the fixture with `extra` in its `.phy`.
fn qc(extra: Vec<KvBlock>) -> String {
    let mut ir = super::fixture::ir();
    let blocks = &mut ir.physics.as_mut().unwrap().blocks;
    blocks.splice(0..0, extra);
    let files = qc_files(&ir, &Names::new(&ir), QcOptions::default());
    files[0].text.clone()
}

#[test]
fn ragdoll_rules_are_written() {
    let friction = [
        ("animfrictionmin", "1.0"),
        ("animfrictionmax", "400.0"),
        ("animfrictiontimein", "0.5"),
        ("animfrictiontimeout", "0.3"),
        ("animfrictiontimehold", "0.1"),
    ];
    let text = qc(vec![
        block(
            "solid",
            &[("name", "arm"), ("massbias", "2"), ("drag", "1.5")],
        ),
        block(
            "collisionrules",
            &[("collisionpair", "0,1"), ("collisionpair", "0,9")],
        ),
        block("animatedfriction", &friction),
        block("editparams", &[("jointmerge", "root,neck")]),
    ]);
    for line in [
        "  $jointmassbias \"arm\" 2\n",
        "  $drag 1.5\n",
        "  $jointcollide \"root\" \"head\"\n",
        "  $animatedfriction 1 400 0.5 0.1 0.3\n",
        "  $jointmerge \"root\" \"neck\"\n",
        // Stored as 0.5: studiomdl keeps a fifth of what it reads.
        "  $jointconstrain \"head\" x limit -30 30 2.5\n",
    ] {
        assert!(text.contains(line), "{line}{text}");
    }
    assert_eq!(text.matches("$jointcollide").count(), 1);
}

/// Breakable props name their gibs in blocks studiomdl only copies.
#[test]
fn other_blocks_become_collision_text() {
    assert!(!qc(Vec::new()).contains("$collisiontext"));
    let gib = [("model", "props/gib01"), ("fadetime", "20\"\n$evil")];
    let text = qc(vec![block("break", &gib), block("a }\n$evil", &[])]);
    let want = "$collisiontext\n{\nbreak {\n  \"model\" \"props/gib01\"\n  \"fadetime\" \"20$evil\"\n}\na____evil {\n}\n}\n";
    assert!(text.ends_with(want), "{text}");
}

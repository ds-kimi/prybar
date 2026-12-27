use super::rules::{rule, ruled, WHOLE};
use super::{qc, with_chains};
use std::time::{Duration, Instant};

/// Offsets cannot tell where a hand is; hostile indices name nothing.
#[test]
fn rules_that_cannot_be_rebuilt_are_not_options() {
    let text = ruled(0x4, vec![rule(1, 0, WHOLE)]);
    assert!(text.contains("  //  ikrule \"rhand\" touch"), "{text}");
    let mut lost = rule(1, 0, WHOLE);
    lost.bone = 999;
    let text = ruled(
        0,
        vec![
            rule(1, -1, WHOLE),
            rule(3, 99, WHOLE),
            rule(2, 0, WHOLE),
            lost,
        ],
    );
    assert!(!text.contains("ikrule"), "{text}");
}

/// A rule for each of very many chains: a search per chain took minutes.
#[test]
fn many_chains_are_looked_up_once() {
    let mut ir = with_chains();
    let chain = ir.ik_chains[0].clone();
    ir.ik_chains = vec![chain; 100_000];
    let rules = (0..100_000).map(|c| rule(4, c, WHOLE));
    ir.animations[0].ik_rules = rules.collect();
    let start = Instant::now();
    assert!(!qc(&ir).contains("ikrule"));
    assert!(start.elapsed() < Duration::from_secs(10));
}

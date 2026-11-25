//! A 1024 px render of a 10k-triangle textured model; the target is
//! well under a second in release.

#[path = "../tests/render/fixtures/mod.rs"]
mod fixtures;

use criterion::{criterion_group, criterion_main, Criterion};
use prybar_render::{render, Alpha, Options};

fn bench(c: &mut Criterion) {
    let ir = fixtures::sphere(70, 72);
    let mut map = fixtures::Map::default();
    fixtures::with(&mut map, 0, [180, 120, 60, 255], Alpha::Opaque);
    let opts = Options::default();
    c.bench_function("render_10k_1024", |b| {
        b.iter(|| render(&ir, &opts, &mut map).unwrap())
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);

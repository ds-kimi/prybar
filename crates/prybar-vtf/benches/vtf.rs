//! Decoding speed of a 1024x1024 DXT5 and BGRA8888 mip 0, and encoding
//! speed of a 2048x2048 DXT5 with its full mip chain (target: < 1 s).

use criterion::{criterion_group, criterion_main, Criterion};
use prybar_vtf::{encode, EncodeOptions, OutFormat, Vtf};

#[path = "../tests/support/images.rs"]
mod images;
#[path = "../tests/support/mod.rs"]
mod support;

fn bench(c: &mut Criterion) {
    let dxt5 = support::vtf(5, 15, (1024, 1024), 1, &vec![0x5a; 1024 * 1024]);
    let vtf = Vtf::parse(dxt5).unwrap();
    c.bench_function("vtf_dxt5_1024", |b| {
        b.iter(|| vtf.decode(0).unwrap().rgba.len())
    });
    let bgra = support::vtf(2, 12, (1024, 1024), 1, &vec![0x5a; 1024 * 1024 * 4]);
    let vtf = Vtf::parse(bgra).unwrap();
    c.bench_function("vtf_bgra_1024", |b| {
        b.iter(|| vtf.decode(0).unwrap().rgba.len())
    });
    let img = images::photo(2048, 2048);
    let opts = EncodeOptions::new(OutFormat::Dxt5);
    let mut group = c.benchmark_group("encode");
    group.sample_size(10);
    group.bench_function("vtf_encode_dxt5_2048_mips", |b| {
        b.iter(|| encode(&img, &opts).unwrap().len())
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);

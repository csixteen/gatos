use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use gatos_prim::function::{compose1, ext::Compose1 as _};

fn benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("compose1");

    // Construct composed function and call it once
    group.bench_function("build_and_call", |b| {
        b.iter(|| {
            let f = |x: i32| x.wrapping_mul(2);
            let g = |x: i32| x.wrapping_add(1);
            let gof = compose1(g, f);
            black_box(gof(black_box(10)))
        })
    });

    group.bench_function("trait_build_and_call", |b| {
        b.iter(|| {
            let f = |x: i32| x.wrapping_mul(2);
            let g = |x: i32| x.wrapping_add(1);
            let gof = g.compose(f);
            black_box(gof(black_box(10)))
        })
    });

    // Construct composed function once, then calls it several times
    group.bench_function("build_once_and_call", |b| {
        let f = |x: i32| x.wrapping_mul(2);
        let g = |x: i32| x.wrapping_add(1);
        let gof = compose1(g, f);
        b.iter(|| black_box(gof(black_box(10))))
    });

    group.bench_function("trait_build_once_and_call", |b| {
        let f = |x: i32| x.wrapping_mul(2);
        let g = |x: i32| x.wrapping_add(1);
        let gof = g.compose(f);
        b.iter(|| black_box(gof(black_box(10))))
    });

    group.finish();
}

criterion_group!(benches, benchmark);
criterion_main!(benches);

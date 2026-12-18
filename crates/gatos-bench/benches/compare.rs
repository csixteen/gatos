use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use gatos_bench::{
    ITEMS, PICK, checked_double, combinations_gatos, combinations_native, combinations2_native,
    traverse_gatos, traverse_input, traverse_native,
};

fn compare(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("combinations_16_choose_4");

    group.bench_function("gatos", |b| {
        b.iter(|| combinations_gatos(black_box(PICK), black_box(&ITEMS)))
    });
    group.bench_function("native", |b| {
        b.iter(|| combinations_native(black_box(PICK), black_box(&ITEMS)))
    });
    group.bench_function("native2", |b| {
        b.iter(|| combinations2_native(black_box(PICK), black_box(&ITEMS)))
    });

    group.finish();

    for (name, fail_first) in [("traverse_success", false), ("traverse_first_error", true)] {
        let input = traverse_input(fail_first);
        let mut group = criterion.benchmark_group(name);
        group.bench_function("gatos", |b| {
            b.iter_batched(
                || input.clone(),
                |values| traverse_gatos(black_box(values), checked_double),
                BatchSize::LargeInput,
            )
        });
        group.bench_function("native", |b| {
            b.iter_batched(
                || input.clone(),
                |values| traverse_native(black_box(values), checked_double),
                BatchSize::LargeInput,
            )
        });
        group.finish();
    }
}

criterion_group!(benches, compare);
criterion_main!(benches);

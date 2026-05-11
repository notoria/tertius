extern crate criterion;
extern crate prolog_unicode as unicode;

use core::hint::black_box as fench;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use unicode::GeneralCategory;

fn count(c: &mut Criterion) {
    use GeneralCategory::*;
    c.bench_function("all", |b| {
        b.iter(|| {
            (0..=char::MAX as u32)
                .filter_map(|code| char::try_from(code).ok())
                .count()
        })
    });
    c.bench_function("general_category", |b| {
        b.iter(|| {
            (0..=char::MAX as u32)
                .filter_map(|code| char::try_from(code).ok())
                .filter(|&c| unicode::general_category(c).is_some())
                .count()
        })
    });
}

criterion_group!(benches, count);
criterion_main!(benches);

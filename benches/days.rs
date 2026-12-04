use aoc2026::DAYS;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_days(c: &mut Criterion) {
    for (i, parts) in DAYS.iter().enumerate() {
        let day = i + 1;
        let contents = std::fs::read_to_string(format!("data/{day}"))
            .unwrap_or_else(|_| panic!("Failed to read data for day {day}"));
        let lines: Vec<&str> = contents.lines().collect();

        let mut group = c.benchmark_group(format!("day{day}"));
        for (p, f) in parts.iter().enumerate() {
            group.bench_function(format!("part{}", p + 1), |b| {
                b.iter_batched(
                    || lines.clone(),
                    |input| f(black_box(input)),
                    criterion::BatchSize::SmallInput,
                )
            });
        }
        group.finish();
    }
}

criterion_group!(benches, bench_days);
criterion_main!(benches);

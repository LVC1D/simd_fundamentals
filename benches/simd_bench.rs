use criterion::{criterion_group, criterion_main, Criterion};
use week6_simd_fundamentals::{div_scalar, div_simd, mul_scalar, mul_simd};
use std::hint::black_box;

fn bench_division(c: &mut Criterion) {
    let a: Vec<f32> = (0..1000).map(|i| i as f32 + 1.0).collect();
    let b: Vec<f32> = (0..1000).map(|i| i as f32 + 1.0).collect();
    let mut result = vec![0.0; 1000];

    c.bench_function("div_scalar_1000", |bencher| {
        bencher.iter(|| {
            div_scalar(
                black_box(&a),
                black_box(&b),
                black_box(&mut result)
            );
        });
    });

    c.bench_function("div_simd_1000", |bencher| {
        bencher.iter(|| {
            div_simd(
                black_box(&a),
                black_box(&b),
                black_box(&mut result)
            );
        });
    });
}

fn bench_multiplication(c: &mut Criterion) {
    let a: Vec<f32> = (0..1000).map(|i| i as f32 + 1.0).collect();
    let b: Vec<f32> = (0..1000).map(|i| i as f32 + 1.0).collect();
    let mut result = vec![0.0; 1000];

    c.bench_function("mul_scalar_1000", |bencher| {
        bencher.iter(|| {
            mul_scalar(
                black_box(&a),
                black_box(&b),
                black_box(&mut result)
            );
        });
    });

    c.bench_function("mul_simd_1000", |bencher| {
        bencher.iter(|| {
            mul_simd(
                black_box(&a),
                black_box(&b),
                black_box(&mut result)
            );
        });
    });
}

criterion_group!(benches, bench_division, bench_multiplication);
criterion_main!(benches);

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use humanizer::analyzer::analyze_text;
use humanizer::config::{HumanizerConfig, WritingContext};
use humanizer::humanizer::humanize_text;

const SAMPLE_PROSE: &str = "\
In order to evaluate the Zero-Knowledge Proof pipeline (Smith et al., 2024) [1, 2], \
we tested `verify_proof()` on 2026-03-15. Utilization of the aforementioned methodology \
facilitates the implementation of an effective operational framework. The researchers \
conducted the experiment and can't ignore 42.5% latency drops ($p < 0.05$).";

fn benchmark_engine(c: &mut Criterion) {
    let cfg = HumanizerConfig::default();

    c.bench_function("analyze_text", |b| {
        b.iter(|| analyze_text(black_box(SAMPLE_PROSE), WritingContext::Academic, &cfg))
    });

    c.bench_function("humanize_text_academic", |b| {
        b.iter(|| humanize_text(black_box(SAMPLE_PROSE), WritingContext::Academic, &cfg).unwrap())
    });

    c.bench_function("humanize_text_professional", |b| {
        b.iter(|| {
            humanize_text(black_box(SAMPLE_PROSE), WritingContext::Professional, &cfg).unwrap()
        })
    });
}

criterion_group!(benches, benchmark_engine);
criterion_main!(benches);

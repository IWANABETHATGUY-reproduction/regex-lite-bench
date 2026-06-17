//! Criterion harness: `regex` vs `regex-lite` on the rolldown replace-plugin hot path.
//!
//! Three scenarios, mirroring the two regex user paths in rolldown:
//!   * replace scan WITH keys     — `captures_iter` over source that contains the keys,
//!   * replace scan NO keys       — the common case (most modules never mention the keys),
//!                                  which is the prefilter's best case, and
//!   * include/exclude filter     — `is_match` on a short module id.
//!
//! Each replace-scan group sets `Throughput::Bytes` so Criterion reports MB/s alongside time.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use regex_lite_bench::{
  build_code, replace_pattern, FILTER_PATTERN, MODULE_IDS, SIZES,
};
use std::hint::black_box;

/// Bench `captures_iter().count()` for both engines across `SIZES`, for one match density.
fn bench_replace_scan(c: &mut Criterion, with_keys: bool) {
  let density = if with_keys { "with_keys" } else { "no_keys" };
  let mut group = c.benchmark_group(format!("replace_scan/{density}"));

  let pattern = replace_pattern();
  let re = regex::Regex::new(&pattern).unwrap();
  let rl = regex_lite::Regex::new(&pattern).unwrap();

  for &(bytes, label) in SIZES {
    let code = build_code(bytes, with_keys);
    // Sanity: both engines must agree, otherwise the comparison is meaningless.
    assert_eq!(re.captures_iter(&code).count(), rl.captures_iter(&code).count());

    group.throughput(Throughput::Bytes(code.len() as u64));
    group.bench_with_input(BenchmarkId::new("regex", label), &code, |b, code| {
      b.iter(|| re.captures_iter(black_box(code)).count());
    });
    group.bench_with_input(BenchmarkId::new("regex-lite", label), &code, |b, code| {
      b.iter(|| rl.captures_iter(black_box(code)).count());
    });
  }
  group.finish();
}

/// Bench `is_match` on a batch of short module ids — the include/exclude filter path.
fn bench_filter(c: &mut Criterion) {
  let mut group = c.benchmark_group("filter_is_match");
  let fre = regex::Regex::new(FILTER_PATTERN).unwrap();
  let frl = regex_lite::Regex::new(FILTER_PATTERN).unwrap();

  group.throughput(Throughput::Elements(MODULE_IDS.len() as u64));
  group.bench_function("regex", |b| {
    b.iter(|| MODULE_IDS.iter().filter(|s| fre.is_match(black_box(s))).count());
  });
  group.bench_function("regex-lite", |b| {
    b.iter(|| MODULE_IDS.iter().filter(|s| frl.is_match(black_box(s))).count());
  });
  group.finish();
}

fn benches(c: &mut Criterion) {
  bench_replace_scan(c, true);
  bench_replace_scan(c, false);
  bench_filter(c);
}

criterion_group!(regex_lite, benches);
criterion_main!(regex_lite);

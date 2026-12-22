//! Benchmarks for the foundational core types.
//!
//! These establish the harness while the runtime is still at the foundations
//! stage. Component crates add their own benchmarks as real hot paths appear.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use openflash_core::{Clock, FrameBuffer, ManualClock};

/// Validating a 1080p frame is a per-frame operation in the presentation path.
fn frame_buffer_validation(c: &mut Criterion) {
    let pixels = vec![0u8; 1920 * 1080 * 4];
    let mut group = c.benchmark_group("frame_buffer");
    group.throughput(Throughput::Bytes(pixels.len() as u64));
    group.bench_function("new_1080p", |b| {
        b.iter(|| FrameBuffer::new(1920, 1080, 1920 * 4, black_box(&pixels)).expect("valid frame"))
    });
    group.finish();
}

/// The playback loop advances and reads the clock every frame.
fn manual_clock(c: &mut Criterion) {
    c.bench_function("manual_clock/advance", |b| {
        let clock = ManualClock::new();
        b.iter(|| clock.advance(black_box(Duration::from_millis(16))))
    });
    c.bench_function("manual_clock/elapsed", |b| {
        let clock = ManualClock::new();
        clock.set(Duration::from_secs(1));
        b.iter(|| black_box(clock.elapsed()))
    });
}

criterion_group!(benches, frame_buffer_validation, manual_clock);
criterion_main!(benches);

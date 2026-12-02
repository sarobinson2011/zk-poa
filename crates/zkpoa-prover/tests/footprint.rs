use std::alloc::System;
use std::io::{self, BufReader, Read};
use std::time::{Duration, Instant};

use rand_core::OsRng;
use stats_alloc::{Region, Stats, StatsAlloc, INSTRUMENTED_SYSTEM};
use zkpoa_core::CHUNK_SIZE;

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

const ENGAGEMENT: &str = "AUDIT-FOOTPRINT";
const NONCE: &str = "1000000062b455f412a69705b5120000";
const TIMESTAMP: &str = "2026-12-02T12:05:00Z";

struct SyntheticStream {
    remaining: usize,
}

impl Read for SyntheticStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        assert_eq!(buffer.len(), CHUNK_SIZE);
        let length = self.remaining.min(buffer.len());
        buffer[..length].fill(0xa5);
        self.remaining -= length;
        Ok(length)
    }
}

fn measure(bytes: usize) -> (Duration, Stats) {
    let commitment = zkpoa_core::commit(
        SyntheticStream { remaining: bytes },
        ENGAGEMENT,
        NONCE,
        TIMESTAMP,
    )
    .unwrap();

    let region = Region::new(ALLOCATOR);
    let start = Instant::now();
    let stream = BufReader::with_capacity(CHUNK_SIZE, SyntheticStream { remaining: bytes });
    let proof = zkpoa_core::prove(stream, &commitment, TIMESTAMP, &mut OsRng).unwrap();
    let elapsed = start.elapsed();
    let stats = region.change();

    assert_eq!(proof.telemetry.bytes_streamed, bytes as u64);
    zkpoa_core::verify(&commitment, &proof).unwrap();
    println!(
        "{bytes:>9} bytes | {:>8.3} ms | {} heap bytes requested | {} allocations | {} reallocations",
        elapsed.as_secs_f64() * 1000.0,
        stats.bytes_allocated,
        stats.allocations,
        stats.reallocations,
    );
    (elapsed, stats)
}

#[test]
#[ignore = "run the timing and allocation gate in the release profile"]
fn proves_a_100_mb_stream_under_500_ms_with_bounded_allocations() {
    let (_, small) = measure(CHUNK_SIZE);
    let (elapsed, medium) = measure(100_000_000);
    let (_, large) = measure(512_000_000);

    assert!(
        elapsed < Duration::from_millis(500),
        "100 MB proof took {elapsed:?}"
    );
    for stats in [small, medium, large] {
        assert_eq!(stats.reallocations, 0);
        assert_eq!(stats.allocations, small.allocations);
        assert_eq!(stats.bytes_allocated, small.bytes_allocated);
        // Total allocation requests bound peak additional heap use during the proof.
        assert!(stats.bytes_allocated <= CHUNK_SIZE + 1024);
    }
}

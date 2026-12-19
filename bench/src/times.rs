// Copyright 2026 The crc32fast-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times checksums. This file also compiles against the Rust crate `crc32fast`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

// The best of 7 runs.
fn one(hash: fn(&[u8]) -> u32, name: &str, len: usize, rounds: usize) {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    let mut best = u64::MAX;
    for _ in 0..7 {
        let mut sum: u32 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(hash(black_box(&data)));
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 100 / best;
    println!("{:<12} {:>8}.{} ns {:>4}.{:02} GB/s", name, tenths / 10, tenths % 10, speed / 100, speed % 100);
}

pub fn all(hash: fn(&[u8]) -> u32) {
    one(hash, "8 bytes", 8, 20000000);
    one(hash, "64 bytes", 64, 10000000);
    one(hash, "1 KiB", 1024, 1000000);
    one(hash, "16 KiB", 16384, 100000);
    one(hash, "1 MiB", 1048576, 1000);
}

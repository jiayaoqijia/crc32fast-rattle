// Copyright 2026 The crc32fast-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

// The crate without its machine instructions for polynomials, so with tables only. Its benchmarks use this function too.
fn tables(bytes: &[u8]) -> u32 {
    let mut hasher = crc32fast::Hasher::internal_new_baseline(0, 0);
    hasher.update(bytes);
    hasher.finalize()
}

fn main() {
    times::all(crc32fast::hash);
    println!("With tables only:");
    times::all(tables);
}

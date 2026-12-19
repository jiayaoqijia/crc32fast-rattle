// Copyright 2026 The crc32fast-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the checksums of the Rust crate `crc32fast` 1.5.6.
//!
//! A line is `KIND START AMOUNT PATTERN SEED LENGTH SUM TOTAL`, with all numbers in base 10. PATTERN, SEED and LENGTH
//! name the bytes (`bytes.rs`). The kinds are:
//!
//! - `s`: `hash`
//! - `p`: `new_with_initial_len(START, AMOUNT)`, then `update` for each piece, and `total_len`
//! - `c`: the same, but each piece has its own checksum, and they are put together by `combine`
//! - `n`: `new_with_initial_len(SEED, SEED)`, combined with `new_with_initial_len(START, AMOUNT)` and no bytes
//! - `h`: the `Hasher`, with the pieces and then one integer of each type

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;

use crc32fast::Hasher;
use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=520).collect();
    lengths.extend([(1 << 20) - 1, 1 << 20, (1 << 20) + 5, 3_000_001]);
    for _ in 0..1500 {
        let wide = random.next() % 18;
        lengths.push((random.next() % (1 << wide)) as usize);
    }

    for len in lengths {
        for pattern in 0..5 {
            let seed = random.next();
            let data = bytes::bytes(pattern, seed, len);
            let mut line = |kind: char, start: u32, amount: u64, sum: u64, total: u64| {
                writeln!(out, "{kind} {start} {amount} {pattern} {seed} {len} {sum} {total}").unwrap();
            };
            line('s', 0, 0, crc32fast::hash(&data) as u64, 0);

            let start = match random.next() % 4 {
                0 => u32::MAX,
                1 => 0,
                _ => random.next() as u32,
            };
            // Also a number of bytes so large that the sum wraps
            let shift = random.next() % 64;
            let amount = if random.next() % 8 == 0 { u64::MAX } else { random.next() >> shift };

            let mut whole = Hasher::new_with_initial_len(start, amount);
            let mut parts = Hasher::new_with_initial_len(start, amount);
            let mut hashed = Hasher::default();
            let mut from = 0;
            for to in bytes::cuts(seed, len) {
                whole.update(&data[from..to]);
                let mut part = Hasher::new();
                part.update(&data[from..to]);
                parts.combine(&part);
                std::hash::Hasher::write(&mut hashed, &data[from..to]);
                from = to;
            }
            line('p', start, amount, whole.clone().finalize() as u64, whole.total_len());
            line('c', start, amount, parts.clone().finalize() as u64, parts.total_len());

            let mut far = Hasher::new_with_initial_len(seed as u32, seed);
            far.combine(&Hasher::new_with_initial_len(start, amount));
            line('n', start, amount, far.clone().finalize() as u64, far.total_len());

            use std::hash::Hasher as _;
            hashed.write_u8(seed as u8);
            hashed.write_u16(seed as u16);
            hashed.write_u32(seed as u32);
            hashed.write_u64(seed);
            hashed.write_usize(seed as usize);
            line('h', 0, 0, hashed.finish(), 0);
        }
    }
}

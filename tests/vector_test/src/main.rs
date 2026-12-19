// Copyright 2026 The crc32fast-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Computes the checksums of the file named on the command line, which tests/oracle wrote. Its first lines say how to
// read it.

mod bytes;

use crc32fast::Hasher;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

// The checksum, and the number of bytes where the line has it.
fn checksum(kind: u8, start: u32, amount: u64, pattern: u64, seed: u64, len: usize) -> (u64, u64) {
    let data = bytes::bytes(pattern, seed, len);
    let mut from = 0;
    if kind == b's' {
        return (crc32fast::hash(&data) as u64, 0);
    }
    if kind == b'h' {
        let mut hasher = Hasher::default();
        for to in bytes::cuts(seed, len) {
            std::hash::Hasher::write(&mut hasher, &data[from..to]);
            from = to;
        }
        std::hash::Hasher::write_u8(&mut hasher, seed as u8);
        std::hash::Hasher::write_u16(&mut hasher, seed as u16);
        std::hash::Hasher::write_u32(&mut hasher, seed as u32);
        std::hash::Hasher::write_u64(&mut hasher, seed);
        std::hash::Hasher::write_usize(&mut hasher, seed as usize);
        return (std::hash::Hasher::finish(&hasher), 0);
    }
    let mut hasher = Hasher::new_with_initial_len(start, amount);
    if kind == b'n' {
        let other = hasher;
        hasher = Hasher::new_with_initial_len(seed as u32, seed);
        hasher.combine(&other);
    } else {
        for to in bytes::cuts(seed, len) {
            if kind == b'p' {
                hasher.update(&data[from..to]);
            } else {
                let mut part = Hasher::new();
                part.update(&data[from..to]);
                hasher.combine(&part);
            }
            from = to;
        }
    }
    let total = hasher.total_len();
    (hasher.finalize() as u64, total)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (start, next) = number(&data, from + 2);
        let (amount, next) = number(&data, next);
        let (pattern, next) = number(&data, next);
        let (seed, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let (sum, next) = number(&data, next);
        let (total, next) = number(&data, next);
        if checksum(kind, start as u32, amount, pattern, seed, len as usize) == (sum, total) {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}

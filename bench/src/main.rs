// Copyright 2026 The crc32fast-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

fn main() {
    times::all(crc32fast::hash);
}

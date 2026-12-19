# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `crc32fast`

Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors, under the [MIT](licenses/crc32fast/LICENSE-MIT) or
[Apache-2.0](licenses/crc32fast/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `crc32fast/src/lib.rt` | The interface of version 1.5.6, in its `src/lib.rs`: the names, the signatures and what each function does |
| `crc32fast/src/bytes.rt` | The idea of its `src/baseline.rs`: 16 bytes at a time, with a table for each |
| `crc32fast/src/combine.rt` | The idea of its `src/combine.rs`: many bytes of 0 at once, by powers of a polynomial |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. The
tables in `crc32fast/src/table.rt` were computed from the definition, and the proofs check them against it.

## Other CRC-32s in Rattle

[image-rt/rattle-png](https://github.com/image-rt/rattle-png/tree/18bd7f3ba49237cba321488bda189e415152f185) and
[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/crc32) have one each, with a proof.
Nothing here comes from them.

## The definition

`crc32fast/specs/Lib.antt` follows the sample code in section 8 of [RFC 1952](https://www.rfc-editor.org/rfc/rfc1952),
by P. Deutsch. It copies no text or code from there. Reading 16 bytes at a time is known as slicing, and goes back to M.
Kounavis and F. Berry of Intel.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

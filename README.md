<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">crc32fast-rattle</h1>

<p align="center">
  <strong>The CRC-32 checksum, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/srijs/rust-crc32fast"><code>crc32fast</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20crc32fast%201.5.6-50%2C625%20cases-blue" alt="tested against crc32fast 1.5.6: 50,625 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/srijs/rust-crc32fast"><img src="https://img.shields.io/badge/port%20of-crc32fast-dea584?logo=rust&amp;logoColor=white" alt="port of: crc32fast" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

CRC-32 is the checksum in each gzip and zip file, and in every chunk of a PNG file. Its definition divides a polynomial,
one bit at a time. Fast code looks up the result for 16 bytes at once in a table of 4,096 numbers instead, and a wrong
number there shows up for a few inputs only. Here the proof computes every entry again, for every input there is.

```rust
use crc32fast::Hasher;

assert!(crc32fast::hash(b"123456789") == 0xcbf4_3926);

let mut first = Hasher::new();
first.update(b"1234");
let mut second = Hasher::new();
second.update(b"56789");
first.combine(&second);  // needs the two checksums and a length, and no bytes
assert!(first.finalize() == 0xcbf4_3926);
```

| Claim | Basis |
|:--|:--|
| Each function gives the CRC-32 that RFC 1952 describes, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate, in 50,625 cases | **Tested** |
| It is about 7 times slower than the Rust crate on 1 KiB and more, since that uses special instructions of the processor | **Measured**, on one machine |

CRC-32 finds accidents, not attacks: anyone can make two texts with the same checksum.

**Related work.** Two other projects have a proved CRC-32 in Rattle:
[image-rt/rattle-png](https://github.com/image-rt/rattle-png/tree/18bd7f3ba49237cba321488bda189e415152f185), for its PNG files, and
[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/crc32), also in pieces. What this one adds is
the whole interface of the Rust crate, with a proved `combine`.

## Features

- **Proved from the definition**, for slices of every length and for pieces.
- **`combine` joins two checksums without their bytes**, so parts of a file can be done side by side. It is proved for
  every length.
- **No `unsafe`**: the code is tables and shifts.
- **The interface of the Rust crate**, without [two details](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/crc32fast-rattle.git
cd crc32fast-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/crc32fast.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crc32fast.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "crc32fast_rattle")
local_path_override(module_name = "crc32fast_rattle", path = "../crc32fast-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@crc32fast_rattle//crc32fast",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the whole definition
that the contracts rest on, from [`crc32fast/specs/Lib.antt`](crc32fast/specs/Lib.antt). It takes a bit at a time, and
`bit_xor` is the addition of polynomials:

```
shifted crc = bit_xor (crc / 2) (cond (test_bit crc 0) 0xedb88320 0)

after zero crc = crc
after (suc n) crc = after n (shifted crc)

register crc [] = crc
register crc (byte ∷ rest) = register (after 8 (bit_xor crc byte)) rest

update crc bytes = bit_xor (register (bit_xor crc 0xffffffff) bytes) 0xffffffff

crc32 bytes = update 0 bytes
```

```mermaid
flowchart LR
    src["<b>crc32fast/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>crc32fast/specs</b><br/>the checksum, bit by bit"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>crc32fast/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `hash` | The result is `crc32` of the bytes |
| `Hasher::new`, `default`, `reset` | The checksum is 0, that of no bytes, and the count of bytes is 0 |
| `Hasher::new_with_initial`, `new_with_initial_len` | They go on from the given checksum, whatever it is |
| `Hasher::update` | The checksum becomes `update` of the old one and the bytes, and the count grows by their number |
| `Hasher::finalize`, `total_len` | They give the checksum and the count |
| `Hasher::combine` | The checksum becomes that of both parts in a row, and the counts are added |
| `std::hash::Hasher for Hasher` | `finish` gives the checksum of all bytes that were written, however they were cut |

The count is kept modulo 2 ^ 64. [`crc32fast/specs/Lemmas.antt`](crc32fast/specs/Lemmas.antt) has laws for callers, such
as that `combine` gives the checksum of the whole. [`example`](example) uses it for a message in two parts.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`crc32fast/src/lib.rt`](crc32fast/src/lib.rt), and the definition
  above. The proof checker also computes [known checksums](crc32fast/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Tables | Contracts and specification | Proofs |
|--:|--:|--:|--:|
| 149 | 418 | 52 | 553 |

That is about four lines of proof for each line of code. They rest on two facts about polynomials: shifting a sum is
the same as adding what was shifted, and shifting a product is the same as shifting one factor. The proof checker finds
out about the tables by itself, by computing them.

## Design

**Bytes.** Since shifting a sum is adding what was shifted, 16 bytes can be looked up each by itself. The first four
meet the old checksum, and row `k` of the table has each byte after `k + 1` bytes of 0:

```mermaid
flowchart LR
    old["the register<br/>4 bytes"] --> x(("⊕"))
    in["16 bytes"] -- "bytes 0 to 3" --> x
    x --> hi["<b>rows 15 to 12</b><br/>4 look-ups"]
    in -- "bytes 4 to 15" --> lo["<b>rows 11 to 0</b><br/>12 look-ups"]
    hi --> sum(("⊕"))
    lo --> sum
    sum --> new["the new register"]
    new -- "next 16 bytes" --> old
    classDef look fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class hi,lo look
    class new done
```

**`combine`.** The second part's bytes move the first checksum on by that many bytes of 0, which multiplies it by a
power of x. A table has that power for 1, 2, 4, 8 bytes and so on, and the bits of the length say which ones to
multiply. So no length takes more than 64 products:

```mermaid
flowchart LR
    a["checksum of <b>1234</b><br/>9be3e0a3"] --> one["· x to the 8 · 1"]
    one --> four["· x to the 8 · 4"]
    len["length of <b>56789</b><br/>5 = 1 + 4"] -.-> one
    len -.-> four
    four --> sum(("⊕"))
    b["checksum of <b>56789</b><br/>131da070"] --> sum
    sum --> all["checksum of <b>123456789</b><br/>cbf43926"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class one,four step
    class all done
```

## API

| Part | Available |
|:--|:--|
| Functions | `hash` |
| `Hasher` | `new`, `new_with_initial`, `new_with_initial_len`, `update`, `combine`, `finalize`, `total_len`, `reset`, `Default`, `Clone`, `Debug`, `std::hash::Hasher` |

### What is missing

- The processor's instruction for products of polynomials, `PCLMULQDQ`. Rattle has no function for it, and writing it as
  assembly would need a proof about the machine code. The Rust crate owes its speed to it.
- A `no_std` build.

The count of bytes wraps after 2 ^ 64. In the Rust crate a debug build panics there.

## Use it with an AI model

[`skills/crc32fast-rattle`](skills/crc32fast-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/crc32fast-rattle
/plugin install crc32fast-rattle@crc32fast-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/crc32fast-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Check the CRC-32 of each chunk of this PNG file, and prove that a wrong one is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`crc32fast/src`](crc32fast/src) | The code, with its contracts |
| [`crc32fast/specs`](crc32fast/specs) | The definition of the checksum, and laws for callers |
| [`crc32fast/proofs`](crc32fast/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 50,625 checksums, and compares each with that of the Rust crate 1.5.6, and also the count of
bytes. A fifth each are for `hash`, for pieces that go on from any checksum and count, for pieces that are joined by
`combine`, for `combine` with any count up to 2 ^ 64 - 1, and for `std::hash::Hasher`. The lengths are all up to 520,
some around 1 MiB, 3,000,001 and 1,500 random ones. The bytes are random, all 0, all 255, all high or counting up. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Eleven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the polynomial has a wrong bit
- two rows of the table are mixed up
- a byte of the old checksum is used twice, and another not at all
- some of the last bytes are left out
- the bits aren't flipped at the end
- the count is one too high after each `update`
- `combine` takes the length in bits for one in bytes
- `combine` adds the bytes of 0 to the wrong part
- a factor is shifted without adding the polynomial
- a product leaves out the highest bit
- the power for the wrong place is multiplied

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

One call of `hash`, and the lower the better. `Rust` is `crc32fast` 1.5.6, compiled by rustc 1.97 with LTO. It looks at
the processor when it runs, and here it finds the instructions that it needs. The middle column is the crate without
them, so with tables only, as here.

| Length | This crate | Rust, tables only | Rust, as it comes |
|:--|--:|--:|--:|
| 8 bytes | 10.6 ns | 7.3 ns | **7.1 ns** |
| 64 bytes | 29.4 ns | 25.0 ns | **10.8 ns** |
| 1 KiB | 409 ns | 364 ns | **63 ns** |
| 16 KiB | 6.71 µs | 5.86 µs | **0.93 µs** |
| 1 MiB | 421 µs | 375 µs | **60 µs** |

These are the best of seven runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
For 1 MiB it's 2.5 GB/s here, 2.8 in Rust with tables and 17.4 with the instructions. `bazel run //bench` and `cargo run
--release` in `bench/rust` time the same source.

## FAQ

### Why is it slower than the Rust crate?

That one multiplies polynomials with an instruction of the processor, and Rattle doesn't offer it yet. With tables, as
here, the Rust crate is about 1.1 times as fast on long inputs. If speed is what you need, use the Rust crate.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `crc32fast` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //crc32fast:crc32fast.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/crc32fast-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

crc32fast-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`crc32fast`](https://github.com/srijs/rust-crc32fast), copyright (c) 2018 Sam Rijs,
Alex Crichton and contributors, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).

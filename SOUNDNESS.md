# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives the CRC-32 checksum of gzip, zip and PNG.** This holds for every slice of bytes, every number to
go on from and every way to cut the bytes into pieces. The contracts are in
[`crc32fast/src/lib.rt`](crc32fast/src/lib.rt), and the checksum is defined in
[`crc32fast/specs/Lib.antt`](crc32fast/specs/Lib.antt), a bit at a time.

**`combine` is right for every length**, also for one that no memory could hold. It gets the checksum of two parts from
their own checksums and the length of the second.

**The tables are right.** The proof checker computes all 4,096 entries of one and all 32 of the other from the
definition.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 50,625 cases give the same results. The contracts say nothing of the crate |
| Do two texts with the same checksum have to be equal? | No, and it's easy to make two on purpose. CRC-32 finds accidents, not attacks |
| Which errors does it find? CRC-32 is known to find each single burst of up to 32 bits | Nothing. That follows from the polynomial, and isn't proved here |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

The count of bytes is kept modulo 2 ^ 64, and the contracts say so. After more bytes than that, `combine` would be
wrong.

## What the proofs rest on

- **The definition of the checksum.** It is 14 lines. [`crc32fast/proofs/Examples.antt`](crc32fast/proofs/Examples.antt)
  has known checksums that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a fresh clone, but with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.

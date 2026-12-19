---
name: crc32fast-rattle
description: "Use crc32fast-rattle, a proved CRC-32 checksum for Rattle (the one of gzip, zip, PNG and Ethernet). Use when Rattle code (.rt files) computes or checks a CRC-32, reads or writes gzip, zip or PNG data, joins checksums of parts, when porting Rust code that uses the `crc32fast` crate, or when a proof has to say what a checksum is."
license: GPL-3.0-only
---

# crc32fast-rattle

The CRC-32 checksum of RFC 1952. Its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `crc32fast-rattle`. If there is none, clone `https://github.com/jiayaoqijia/crc32fast-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "crc32fast_rattle")
   local_path_override(module_name = "crc32fast_rattle", path = "../crc32fast-rattle")
   ```

3. Add `"@crc32fast_rattle//crc32fast"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use crc32fast::{hash, Hasher};

let sum = hash(b"123456789");                    // 0xcbf43926, a u32

let mut hasher = Hasher::new();                  // or Hasher::new_with_initial(earlier)
hasher.update(b"1234");
hasher.update(b"56789");
let whole = hasher.finalize();                   // the same number

first.combine(&second);                          // as if first had seen second's bytes after its own
```

- **gzip and zip** store it with its lowest byte first, and PNG with its highest. In PNG it covers the chunk's type and
  data, but not the length.
- **It isn't CRC-32C**, the one of iSCSI, ext4 and SSE4.2's instruction. That has another polynomial.
- **`combine` needs the second one's length**, which a `Hasher` counts. If you go on from a stored checksum, use
  `new_with_initial_len`, since `new_with_initial` counts from 0.
- **It's no protection against attackers.** Two texts with the same checksum are easy to make.
- **It's slower than the Rust crate**, about 2.5 GB/s, because it uses no special instructions.

## Prove with it

`Rattle.crc32fast.specs` has the definitions, on lists of bytes. A contract sees a `Hasher` as a record with the fields
`crc` and `amount`.

| Word | Meaning |
|:--|:--|
| `crc32 bytes` | The checksum |
| `update crc bytes` | The checksum after more bytes. `crc32 bytes` is `update 0 bytes`. |
| `combined first second amount` | What `combine` gives for two checksums and the length of the second part |
| `register crc bytes` | The same as `update`, but without flipping the bits before and after |
| `after n crc` | The register after `n` bits of 0 |

| After | The fact is |
|:--|:--|
| `let sum = hash(bytes)` | `known.hash.ensures.value : result ≡ crc32 bytes.now` |
| `hasher.update(bytes)` | `known.update.ensures.crc : self.new.crc ≡ update self.old.crc bytes.now`, and `.amount` for the count |
| `first.combine(&second)` | `known.combine.ensures.crc : self.new.crc ≡ combined self.old.crc other.now.crc other.now.amount` |

`Rattle.crc32fast.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `update-append crc xs ys` | `update (update crc xs) ys ≡ update crc (xs ++ ys)` |
| `combined-append xs ys` | `combined (crc32 xs) (crc32 ys) (length ys) ≡ crc32 (xs ++ ys)` |
| `after-small n crc small` | A register stays below `2 ^ 32` |

The count is kept modulo `2 ^ 64`, so a proof about `combine` needs `length bytes < 2 ^ 64`. The length of a slice is
known to be less than that. [`example/src/main.rt`](../../example/src/main.rt) joins two parts, and its proof is one
line:

```antt
of_parts-returns known = grind (combined-append known.args.head.now known.args.body.now)
```

In a loop over pieces, let the invariant say `now.hasher.crc ≡ crc32 (what came so far)`, and use `update-append`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.

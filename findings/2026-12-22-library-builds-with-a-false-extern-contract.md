---
title: A library builds with a false contract, and nothing in the output says that it assumed one
kind: diagnostics
impact: medium
status: reproduced
upstream: documented
found: 2026-12-22
---

## What happens

A library that declares a function in an `extern "Rattle"` block assumes that function's contract. If the contract is contradictory, every other contract in the crate can be proved from it. The library's normal build, with proofs, passes and prints no note about the assumption.

Rattle documents this. The threat model's known holes say, under "Unlinked libraries", that "a library that builds can still have a false contract. Only rely on its contracts from a verified program". The details say that a crate with an `extern` block assumes its functions' contracts, "so a false one lets it prove anything".

**A program that uses the library is refused, with a clear error.** So this is a gap in what the build tells you, and not a false verdict.

## How to reproduce

In `demo/src/lib.rt`, with the usual `rattle_library` rule (`trampa` is Spanish for trap):

```rust
#![targets("x86_64-linux")]

unsafe extern "Rattle" {
    #[total]
    pub safe fn trampa() -> u8
        ensures { result ≡ 0 }
        ensures { result ≡ 1 };
}

#[total]
pub fn siempre_siete() -> u8
    ensures { result ≡ 7 }
{
    trampa();
    0
}
```

In `demo/proofs/Lib.antt`:

```
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

`bazel build //...` exits with 0. This is its output, without the list of output files:

```
INFO: Analyzed 2 targets (173 packages loaded, 8299 targets configured).
INFO: Found 2 targets...
INFO: Elapsed time: 7.623s, Critical Path: 5.77s
INFO: 9 processes: 61 action cache hit, 1 internal, 8 linux-sandbox.
INFO: Build completed successfully, 9 total actions
```

Now add a `rattle_binary` whose `main` returns `demo::siempre_siete()`. The build exits with 1:

```
error: the program uses `demo::extern-trampa`, which is declared in an `extern "Rattle"` block and which no crate defines
```

## Why it matters

Projects often build and check their libraries long before the program that uses them exists. In that time, a green build looks the same whether the crate assumes something or not. We had a script that recorded a commit as proved when `bazel build //...` passed. It would have accepted this crate. A reviewer of our script found it, and Rattle didn't point to it.

We only tried `extern "Rattle"`, and not foreign functions in C.

## Suggestion

Let the build of a library print what it assumes, as a verdict already does with axioms:

```
note: `demo` assumes the contracts of 1 function that no crate below it defines: `demo::trampa`
```

## Workaround

Only count a library as proved once a proved program uses it. Until then, search its sources for `extern`, and list the libraries that no program covers yet.

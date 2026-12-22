---
title: Compiling one file without Bazel takes a command with 16 arguments
kind: ergonomics
impact: high
status: reproduced
upstream: documented
found: 2026-12-22
---

## What happens

The obvious first try fails:

```
$ rattle build --unproved --crate-name hola --output hola hola=hola.rs
error: no macro named `println` is in scope
```

The real cause is that the standard library wasn't named. The command that works needs all seven library crates, twice, and their `.rti` files, which only Bazel builds:

```sh
rattle build --unproved --crate-name hola --output hola \
    --library-crates core,os,access,heap,global,alloc,std \
    core=…/core.rti os=…/os.rti access=…/access.rti heap=…/heap.rti \
    global=…/global.rti alloc=…/alloc.rti std=…/std.rti \
    hola=hola.rs,core,std
```

## Why it matters

The compiler's best feature for daily work is its speed: 24 ms for a debug build of a 291-line file, against 198 ms for rustc. Few people will see it, because the way in is Bazel, or this command.

## Suggestion

- `rattle run FILE` and `rattle build FILE`, which find the library next to the compiler and use the file's name as the crate's name.
- When `println!` or another `std` macro is missing and no `std` was given, say "this crate doesn't depend on `std`; add `,core,std` after its root".

## Workaround

A shell function with the library's paths. See [`bench/run.sh`](../bench/run.sh).

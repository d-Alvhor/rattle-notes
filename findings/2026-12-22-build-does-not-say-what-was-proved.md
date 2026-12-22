---
title: A proved build doesn't say what it proved
kind: diagnostics
impact: high
status: reproduced
upstream: documented
found: 2026-12-22
---

## What happens

A proved build ends like any Bazel build:

```
Target //:hola up-to-date:
  bazel-bin/hola
INFO: Build completed successfully, 59 total actions
```

Nothing says that a theorem covers the executable, or what the theorem states. The [reference](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md) documents this ("A proved build that passes usually prints nothing"). Axioms are the exception: the verdict prints them and writes them to `NAME.verdict.axioms`. Otherwise, the evidence is that a file called `NAME.verdict` appears next to the executable, and that file is a byte-for-byte copy of the executable.

## Why it matters

We got it wrong on our first program. We told its owner that a hello world had no verdict, and it had one. A comment in the official `hello` example, about its variants, misled us, and nothing in the build's output corrected us.

The opposite mistake is worse. A program with no contracts passes too, and then the theorem covers memory safety but not that the output is right. A user who sees "verified" may believe more than was proved.

An unproved `rattle build` does say so: "this build checks no proof, so no theorem covers it". The proved one deserves the same line.

## How to reproduce

Build any `rattle_binary` with proofs, read the output, and try to tell which functions have a functional contract.

## Suggestion

Print one line per verdict, and write a machine-readable file next to it. For example:

```
verified: //:hola  safety of 1 crate and its libraries; 0 functions with a functional contract; axioms: none
```

`NAME.verdict.json` could hold the crates, the functions with an `ensures`, the axioms, the unproved modules and the processor and kernel that the model assumes. CI and AI agents could then check claims instead of guessing.

## Workaround

Check that `bazel-bin/NAME.verdict` exists and that Bazel's exit status was 0. The file can be left over from an earlier build, so its existence alone proves nothing.

---
title: With `proved = False`, the Bazel build passes without saying that it checked no proof
kind: diagnostics
impact: low
status: reproduced
upstream: partly documented
found: 2026-12-22
---

## What happens

A rule with `proved = False` skips the crate's proofs, as [the reference](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md) and the guide clearly say. We didn't find it documented that Bazel's output doesn't mention it. A crate with a false contract then builds like any other.

`rattle build --unproved`, without Bazel, does tell you: "this build checks no proof, so no theorem covers it".

This is the other side of [a proved build doesn't say what it proved](2026-12-22-build-does-not-say-what-was-proved.md).

## How to reproduce

In `demo/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "demo",
    deps = ["@rattle//library/std"],
    proved = False,
)
```

In `demo/src/lib.rt`:

```rust
#![targets("x86_64-linux")]

#[total]
pub fn siempre_siete() -> u8
    ensures { result ≡ 7 }
{
    0
}
```

`bazel build //...` exits with 0. This is its output, without the list of output files:

```
INFO: Analyzed 2 targets (173 packages loaded, 8299 targets configured).
INFO: Found 2 targets...
INFO: Elapsed time: 2.144s, Critical Path: 0.15s
INFO: 5 processes: 29 action cache hit, 1 internal, 4 linux-sandbox.
INFO: Build completed successfully, 5 total actions
```

The list of files has one clue: `demo.typing` and `demo.tests.theorem` are missing from it.

## Why it matters

Whoever writes `proved = False` knows what it does. The risk is for whoever only sees the build, such as a CI job, a reviewer or an agent. Searching the build files for the text `proved = False` isn't enough, since the same value can come from a macro, a dictionary or an expression split over several lines.

The damage is limited, because a proved crate can't depend on an unproved one.

## Suggestion

Print the same sentence that `rattle build --unproved` prints, once for each unproved target.

## Workaround

Ask Bazel for the value that it ends up with, and not for the text of the file:

```
bazel query --output=streamed_jsonproto //demo:demo
```

In its answer, the attribute `proved` has a `booleanValue`. We check it, and `proves_on_build`, before we count a crate as proved.

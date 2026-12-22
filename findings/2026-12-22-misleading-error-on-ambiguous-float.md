---
title: "`f64` has no method `sqrt`" is the error for a float whose type is ambiguous
kind: diagnostics
impact: medium
status: reproduced
upstream: not found in docs
found: 2026-12-22
---

## What happens

```rust
fn main() {
    let p = [1.0, 2.0];
    let d = p[0] * p[1];
    println!("{}", d.sqrt());
}
```

Rattle says:

```
error: `f64` has no method `sqrt` in scope
 --> infer.rs:4:22
```

`f64` does have `sqrt`. The real problem is that nothing fixes the type of `d`. With `let p: [f64; 2]` the program compiles and prints `1.4142135623730951`.

In a larger function the same mistake gave `` `_` has no method `sqrt` in scope ``, which is less wrong but gives no hint either.

rustc rejects the program too, and says why (E0689):

```
error[E0689]: can't call method `sqrt` on ambiguous numeric type `{float}`
help: you must specify a type for this binding, like `f32`
```

## How to reproduce

`rattle build --unproved` on the program above, saved as a `.rs` file.

## Why it matters

The message sends the reader to look for a missing import or method. An AI agent that writes Rattle will do the same, and may write its own `sqrt`.

## Suggestion

When a method isn't found on a float or integer literal type that was never fixed, say that the type is ambiguous and suggest an annotation. In the dialect of Rust, "in scope" could also name the trait or module that would bring the method in.

## Workaround

Annotate the first binding: `let p: [f64; 2] = …`.

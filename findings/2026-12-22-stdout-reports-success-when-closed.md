---
title: Writing a result through io::stdout() succeeds when standard output is closed
kind: ergonomics
impact: medium
status: reproduced
upstream: partly documented
found: 2026-12-22
---

## What happens

With standard output closed, `write_all` and `flush` on `io::stdout()` both return `Ok(())`, and nothing is written. A program that checks every result still ends with 0. The low-level `std::io::write(1, …)` returns the error (`EBADF`, 9).

Rust's standard library does the same. Here it is a deliberate choice: in `library/std/src/io/shared_stream.rt`, `write_once` turns `BAD_DESCRIPTOR` into `Ok(bytes.len())`, with the comment "Writing to a closed stream does nothing". That function is private. `fmt/printing.rt` says the same about prints. The README of `std` and `docs/THREAT_MODEL_DETAILS.md` mention a closed stream only for another problem: a file that the program opens can take its number, and a print can land in it.

## How to reproduce

In a program with `#![dialect(Rust)]`:

```rust
fn write(out: &[u8]) -> io::Result<()> {
    let mut stdout = io::stdout();
    stdout.write_all(out)?;
    stdout.flush()
}
```

Return 0 on `Ok` and 2 on `Err`, and run it with its output closed:

```
$ ./program > /dev/full; echo $?
2
$ ./program >&-; echo $?
0
```

Seen with Rattle at commit `3237c149`.

## Why it matters

A program whose output is a verdict must not say "valid" when nobody received the report. The usual test, `/dev/full`, passes, so the gap is easy to miss.

## Suggestion

Say it in the documentation of `io::stdout()`, and name `io::write` as the way to notice.

## Workaround

Loop over `std::io::write(1, rest)`: take 0 as an error, retry on `EINTR`, and return any other error. `tests/programs/cat` has a shorter loop of this kind, without the first two checks.

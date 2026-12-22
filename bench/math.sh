#!/bin/bash
# Builds bench.rs and math.rs with Rattle and rustc, and times them. For std::simd, math.rs needs a nightly rustc.
# usage: RATTLE_HOME=/path/to/rattle/rattle [ROUNDS=7] [CORE=6] [NIGHTLY=nightly] bench/math.sh > raw/NAME.txt
set -euo pipefail
: "${RATTLE_HOME:?set it to the rattle folder of the checkout, which has build/rattle}"
here=$(cd "$(dirname "$0")" && pwd)
out=${OUT:-$here/build}
mkdir -p "$out"
crates=(core os access heap global alloc std)

(cd "$RATTLE_HOME" && bazel build --symlink_prefix="$out/bz-" --output_groups=code "${crates[@]/#///library/}") >&2
rtis=()
for c in "${crates[@]}"; do rtis+=("$c=$out/bz-bin/library/$c/$c.rti"); done

echo "# $(date -u +%FT%TZ) $(uname -sr)"
echo "# $(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2)"
echo "# rattle $(git -C "$RATTLE_HOME" rev-parse --short HEAD), $(rustc -V), $(rustc "+${NIGHTLY:-nightly}" -V)"

for p in bench math; do
    "$RATTLE_HOME/build/rattle" build --unproved -O3 --crate-name "$p" \
        --library-crates "$(IFS=,; echo "${crates[*]}")" "${rtis[@]}" \
        --output "$out/rattle-$p" "$p=$here/$p.rs",core,std >&2
done
flags=(--edition 2021 -C panic=abort -C opt-level=3 -C target-cpu=x86-64-v3 -C codegen-units=1)
rustc "${flags[@]}" "$here/bench.rs" -o "$out/rust-bench"
sed 's/^    a\.swizzle_dyn(places)$/    unsafe { std::arch::x86_64::_mm_shuffle_epi8(a.into(), places.into()).into() }/' \
    "$here/math.rs" > "$out/math-rustc.rs"
nightly=(rustc "+${NIGHTLY:-nightly}" -Z "crate-attr=feature(portable_simd)" "${flags[@]}" "$out/math-rustc.rs")
"${nightly[@]}" -o "$out/rust-math"
"${nightly[@]}" -C overflow-checks=on -o "$out/rust-math-checked"

echo "# load before: $(cut -d' ' -f1-3 /proc/loadavg)"
for _ in $(seq "${ROUNDS:-7}"); do
    for b in rattle-bench rust-bench rattle-math rust-math rust-math-checked; do taskset -c "${CORE:-6}" "$out/$b" | sed "s/^/RUN $b /"; done
done
echo "# load after: $(cut -d' ' -f1-3 /proc/loadavg)"

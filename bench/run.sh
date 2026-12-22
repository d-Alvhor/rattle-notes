#!/bin/bash
# Builds bench.rs with Rattle and rustc, and bench.c with gcc, and times them.
# usage: RATTLE_HOME=/path/to/rattle/rattle [ROUNDS=7] [CORE=6] bench/run.sh > raw/NAME.txt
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
echo "# rattle $(git -C "$RATTLE_HOME" rev-parse --short HEAD), $(rustc -V), $(gcc --version | head -1)"

"$RATTLE_HOME/build/rattle" build --unproved -O3 --crate-name bench \
    --library-crates "$(IFS=,; echo "${crates[*]}")" "${rtis[@]}" \
    --output "$out/rattle" bench="$here/bench.rs",core,std >&2
rustc --edition 2021 -C panic=abort -C opt-level=3 -C target-cpu=x86-64-v3 -C codegen-units=1 \
    "$here/bench.rs" -o "$out/rust"
# No fused multiply-add, which Rust and Rattle don't use unasked.
gcc -O3 -march=x86-64-v3 -ffp-contract=off "$here/bench.c" -o "$out/c" -lm

echo "# load before: $(cut -d' ' -f1-3 /proc/loadavg)"
for _ in $(seq "${ROUNDS:-7}"); do
    for b in rattle rust c; do taskset -c "${CORE:-6}" "$out/$b" | sed "s/^/RUN $b /"; done
done
echo "# load after: $(cut -d' ' -f1-3 /proc/loadavg)"

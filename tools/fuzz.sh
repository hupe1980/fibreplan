#!/usr/bin/env bash
# Every reader under cargo-fuzz, seeded with the test plans: `tools/fuzz.sh SECONDS [TARGET...]`. Several targets run
# side by side. Needs nightly and cargo-fuzz.
set -euo pipefail
cd "$(dirname "$0")/.."
secs="$1"
shift
targets=("$@")
[ ${#targets[@]} -gt 0 ] || targets=(zip geojson shapefile delivery)
corpus=fuzz/corpus
mkdir -p "$corpus"/{zip,geojson,shapefile,delivery}
cp tests/data/*.zip "$corpus/zip/"
cp tests/data/*.geojson "$corpus/geojson/"
unzip -oq tests/data/plan-6.0.zip -d "$corpus/geojson"
# The first byte of a delivery input picks the reader.
i=0
for f in delivery/scan.las delivery/photo-01.jpg delivery/scan.obj delivery/scan.mtl delivery/trajectory.csv addresses.csv; do
    { printf "\\$(printf %o $i)"; cat "tests/data/$f"; } > "$corpus/delivery/$i"
    i=$((i + 1))
done
export RUSTFLAGS=
cargo +nightly fuzz build
pids=()
for target in "${targets[@]}"; do
    cargo +nightly fuzz run "$target" -- -max_total_time="$secs" > "fuzz/$target.log" 2>&1 &
    pids+=($!)
done
failed=0
for i in "${!pids[@]}"; do
    if wait "${pids[$i]}"; then
        echo "${targets[$i]}: $(grep -E '^Done' "fuzz/${targets[$i]}.log")"
    else
        tail -40 "fuzz/${targets[$i]}.log"
        failed=1
    fi
done
exit $failed

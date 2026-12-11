# CI sets this for every job.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally (the fuzz job aside: `just fuzz`).
ci: test lint wasm site deny msrv package

test:
    cargo test --workspace
    cargo run --bin fibreplan -- --edition 5.1 --phase 4 tests/data/plan.zip
    cargo run --bin fibreplan -- --edition 6.0 --phase 4 tests/data/plan-6.0.zip

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

wasm:
    cargo build --lib --target wasm32-unknown-unknown
    cargo build -p fibreplan-web --release --target wasm32-unknown-unknown
    cp target/wasm32-unknown-unknown/release/fibreplan_web.wasm site/static/fibreplan.wasm

# The documentation site with the checker, and the check that the page can send nothing.
site: wasm
    zola --root site build
    python3 -I tools/check_site.py site/static/fibreplan.wasm site/static/checker.js site/public

# The site at http://127.0.0.1:1111, rebuilt on every change.
serve: wasm
    zola --root site serve

# Every reader under cargo-fuzz for `secs` seconds each, seeded with the test plans. Needs nightly.
fuzz secs="60":
    mkdir -p fuzz/corpus/zip fuzz/corpus/geojson fuzz/corpus/shapefile
    cp tests/data/*.zip fuzz/corpus/zip/
    cp tests/data/*.geojson fuzz/corpus/geojson/
    unzip -oq tests/data/plan-6.0.zip -d fuzz/corpus/geojson
    for target in zip geojson shapefile; do RUSTFLAGS= cargo +nightly fuzz run "$target" -- -max_total_time={{secs}}; done

# The invented test plans, written again.
test-data:
    python3 -I tools/make_test_plans.py

deny:
    cargo deny check

msrv:
    cargo +1.88 build --lib

package:
    cargo package --allow-dirty -p fibreplan

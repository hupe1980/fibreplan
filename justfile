# CI sets this for every job.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test lint wasm deny msrv package

test:
    cargo test
    cargo run --example check -- 4 tests/data/plan.zip

lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

wasm:
    cargo build --lib --target wasm32-unknown-unknown

# The invented test plans, written again.
test-data:
    python3 -I tools/make_test_plans.py

deny:
    cargo deny check

msrv:
    cargo +1.88 build --lib

package:
    cargo package --allow-dirty

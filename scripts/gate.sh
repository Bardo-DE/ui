#!/bin/sh
# The gate every change passes: formatting, clippy with warnings denied, the tests (each test
# process in a throwaway home with no session or system bus, through scripts/test-env.sh), the
# doc tests, and cargo-deny.
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --workspace --all-targets --keep-going -- -D warnings
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
export UI_TEST_ROOT="$root"
triple=$(cargo -vV | sed -n 's/^host: //p' | tr 'a-z-' 'A-Z_')
export "CARGO_TARGET_${triple}_RUNNER=$PWD/scripts/test-env.sh"
cargo nextest run --workspace --profile gate
cargo test --workspace --doc
cargo deny check

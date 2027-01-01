#!/bin/sh
set -e

cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
bash scripts/preflight.sh
cargo +1.98.1 fmt --all -- --check
cargo +1.98.1 clippy --locked --workspace --all-targets -- -D warnings
cargo +1.98.1 test --locked --workspace
lake build
lake env leanchecker --fresh ProofLab
PROOFLAB_TEST_REVISION="$(git rev-parse --verify HEAD)"
export PROOFLAB_TEST_REVISION
for target in lean_e2e corpus_e2e public_corpus minimize_e2e guide; do
  bash scripts/test-specialized.sh "$target"
done

#!/usr/bin/env bash
# libtest succeeds even if --ignored selected zero tests. Check each target
# separately so additional tests in one target cannot mask a missing suite.
set -euo pipefail

package=prooflab-lean
case "${1:-}" in
  isolation_e2e|lean_e2e) expected=2 ;;
  corpus_e2e|minimize_e2e|isolation_lean_e2e) expected=1 ;;
  guide|obligation_e2e|fep_e2e|public_corpus) package=prooflab-cli; expected=1 ;;
  *) echo "Unknown specialized test target: ${1:-<missing>}" >&2; exit 2 ;;
esac
if [[ -n "${PROOFLAB_LOG_DIR:-}" ]]; then
  mkdir -p "$PROOFLAB_LOG_DIR"
  log="$PROOFLAB_LOG_DIR/$1.log"
else
  log="$(mktemp)"
  trap 'rm -f -- "$log"' EXIT
fi
cargo +1.98.1 test --locked -p "$package" --test "$1" -- \
  --ignored --nocapture --color never | tee "$log"
if ! grep -Eq "^test result: ok\\. $expected passed; 0 failed; 0 ignored; 0 measured; [0-9]+ filtered out;" "$log"; then
  echo "Expected $expected successful ignored test(s) in $1" >&2
  exit 1
fi

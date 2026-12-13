#!/usr/bin/env bash
# Read-only checks for the PL-3.0 repository controls. Never provision a host
# or launch an untrusted source here. The isolation tests exercise enforcement.
set -euo pipefail
cd "$(dirname "$0")/.."
case "${1:-}" in
  ""|--require-isolation) ;;
  *) echo "Usage: bash scripts/preflight.sh [--require-isolation]" >&2; exit 2 ;;
esac

failed=0
missing() { echo "ERROR: $*" >&2; failed=1; }
rust=1.98.1
lean_version=4.33.1
mathlib=0df444a360eaa60ab8c11dca51a86af692955474

for tool in git rustup elan lean lake cargo cc; do
  command -v "$tool" >/dev/null || missing "missing command: $tool"
done
git rev-parse --verify HEAD || missing "checkout with a Git revision required"
grep -Fxq "channel = \"$rust\"" rust-toolchain.toml || missing "Rust pin mismatch"
for tool in rustc cargo rustfmt clippy-driver; do
  if rustup which --toolchain "$rust" "$tool" >/dev/null; then
    rustup run "$rust" "$tool" --version || missing "$tool cannot start"
  else
    missing "$tool for Rust $rust"
  fi
done
cargo "+$rust" metadata --locked --offline --format-version 1 >/dev/null ||
  missing "run cargo +$rust fetch --locked and check Cargo.lock"

[[ "$(<lean-toolchain)" == "leanprover/lean4:v$lean_version" ]] || missing "Lean pin mismatch"
elan --version || missing "Elan unavailable"
lean_info="$(lean --version)" || missing "Lean unavailable"
echo "$lean_info"
[[ "$lean_info" == "Lean (version $lean_version,"* ]] || missing "expected Lean $lean_version"
lake_info="$(lake --version)" || missing "Lake unavailable"
echo "$lake_info"
[[ "$lake_info" == *"(Lean version $lean_version)" ]] || missing "Lake version mismatch"
lean_path="$(elan which lean)" || missing "Elan cannot resolve Lean"
lake_path="$(elan which lake)" || missing "Elan cannot resolve Lake"
[[ "$(dirname "$lean_path")" == "$(dirname "$lake_path")" ]] ||
  missing "Lake and Lean must use the same toolchain"
grep -Fq "\"$mathlib\"" lakefile.lean || missing "mathlib pin mismatch"
observed="$(git -C .lake/packages/mathlib rev-parse --verify HEAD 2>/dev/null || true)"
echo "mathlib: ${observed:-absent}"
[[ "$observed" == "$mathlib" ]] || missing "expected mathlib $mathlib after lake update"

isolation=0
unavailable() { echo "Isolation unavailable: $*" >&2; isolation=1; }
[[ "$(uname -s)" == Linux ]] || unavailable "Linux required"
[[ -x /usr/bin/bwrap && -u /usr/bin/bwrap && "$(stat -c %u /usr/bin/bwrap)" == 0 ]] ||
  unavailable "administrator-owned setuid /usr/bin/bwrap required"
[[ -x /usr/bin/prlimit ]] || unavailable "/usr/bin/prlimit required"
root="$(realpath -e -- "${PROOFLAB_CGROUP_ROOT:-}" 2>/dev/null || true)"
if [[ -z "$root" || ! -w "$root" || ! -f "$root/cgroup.controllers" ||
      ! -r "$root/cgroup.subtree_control" || "$(stat -f -c %T "$root")" != cgroup2fs ]]; then
  unavailable "PROOFLAB_CGROUP_ROOT must name a delegated cgroup v2 subtree"
elif [[ "$root" == /sys/fs/cgroup || "$root" == "$(stat -c %m "$root")" ]]; then
  unavailable "the cgroup mount root cannot be delegated directly"
elif (( (8#$(stat -c %a "$root") & 022) != 0 )); then
  unavailable "delegation must not be group- or world-writable"
else
  for controller in cpu memory pids; do
    if ! grep -qw "$controller" "$root/cgroup.controllers" ||
       ! grep -qw "$controller" "$root/cgroup.subtree_control"; then
      unavailable "missing active cgroup v2 controller: $controller"
    fi
  done
fi
if (( isolation == 0 )); then
  echo "Isolation prerequisites detected. Enforcement requires the Linux integration tests."
elif [[ "${1:-}" == --require-isolation ]]; then
  failed=1
else
  echo "Only trusted repository controls can be run with this check." >&2
fi
exit "$failed"

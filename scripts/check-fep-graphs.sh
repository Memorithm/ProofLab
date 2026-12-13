#!/usr/bin/env bash
set -euo pipefail

theorems=(
  Passive.singleConsumer Passive.noRenaming Passive.bits Passive.collapse
  Passive.phases Passive.passive Passive.adaptive
  Active.write Active.hit Active.miss Active.replies Active.same Active.different
  Active.separate Active.cover Active.unique Active.identifiable
  Active.decode Active.invalid Active.row Active.invariant Active.representsOfPair Active.certified
  Active.scanPorts Active.terminates
)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
# The graph model needs only Lean core. Compile it without Lake caches or Mathlib.
export LEAN_PATH="$tmp/compiled"
mkdir -p "$LEAN_PATH/ProofLab/FEP"
for unit in Phase Passive Active Certificate Discovery; do
  lean -o "$LEAN_PATH/ProofLab/FEP/$unit.olean" "ProofLab/FEP/$unit.lean"
done
{
  echo 'import ProofLab.FEP.Certificate'
  echo 'import ProofLab.FEP.Discovery'
  printf '#print axioms FEP.%s\n' "${theorems[@]}"
} > "$tmp/Audit.lean"
lean "$tmp/Audit.lean" | tee "$tmp/result"
for thm in "${theorems[@]}"; do
  grep -Fxq "'FEP.$thm' does not depend on any axioms" "$tmp/result"
done

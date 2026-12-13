#!/usr/bin/env bash
set -euo pipefail

theorems=(
  Passive.singleConsumer Passive.noRenaming Passive.bits Passive.collapse
  Passive.phases Passive.passive Passive.adaptive
  Active.write Active.hit Active.miss Active.replies Active.same Active.different
  Active.cover Active.unique Active.identifiable
)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
{
  echo 'import ProofLab.FEP.Active'
  printf '#print axioms FEP.%s\n' "${theorems[@]}"
} > "$tmp/Audit.lean"
lake env lean "$tmp/Audit.lean" | tee "$tmp/result"
for thm in "${theorems[@]}"; do
  grep -Fxq "'FEP.$thm' does not depend on any axioms" "$tmp/result"
done

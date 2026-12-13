#!/usr/bin/env bash
set -euo pipefail

theorems=(
  Passive.singleConsumer Passive.noRenaming Passive.bits Passive.collapse
  Passive.phases Passive.passive Passive.adaptive
  Active.write Active.hit Active.miss Active.replies Active.same Active.different
  Active.separate Active.cover Active.unique Active.identifiable
  Active.decode Active.invalid Active.row Active.invariant Active.representsOfPair Active.certified
)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
{
  echo 'import ProofLab.FEP.Certificate'
  printf '#print axioms FEP.%s\n' "${theorems[@]}"
} > "$tmp/Audit.lean"
lake env lean "$tmp/Audit.lean" | tee "$tmp/result"
for thm in "${theorems[@]}"; do
  grep -Fxq "'FEP.$thm' does not depend on any axioms" "$tmp/result"
done

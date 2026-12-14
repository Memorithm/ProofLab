#!/usr/bin/env bash
# Post-DEV12 development controls, never included in the four-order matrix.
set -euo pipefail
out="$PROOFLAB_LOG_DIR/chain"
mkdir "$out"
lengths=(0 1 1 1 2 3 4 4 1)
index=0
while IFS= read -r question; do
  index=$((index + 1))
  store="$out/q$index"
  # Preserve u64::MAX exactly. Do not pipe numeric inputs through jq.
  printf '%s\n' "$question" > "$store.input"
  rc=0
  target/debug/prooflab search-nat --input "$store.input" --store "$store" \
    --order chain --max-attempts 1 --revision "$PROOFLAB_TEST_REVISION" \
    > "$store.json" || rc=$?
  result="$store/result.json"
  jq -e --slurpfile saved "$result" '.search == $saved[0]' "$store.json" >/dev/null
  if ((index <= 8)); then
    test "$rc" = 0
    receipt=$(jq -er '.attempts[0].record.receipt_sha256' "$result")
    journal="$store/attempts/try-1/record.json"
    test "$(sha256sum "$journal" | cut -d' ' -f1)" = "$receipt"
    jq -e --argjson count "${lengths[$index]}" --slurpfile saved "$journal" '
      .verdict == "accepted" and .remaining == 0 and (.attempts|length) == 1
      and (.probes|length) == 8 and .attempts[0].record.proof_id_hex != null
      and (.attempts[0].script | startswith("exact "))
      and (.attempts[0].script | split("Nat.") | length) == ($count + 1)
      and (.attempts[0].script | split("Eq.trans") | length) == $count
      and $saved[0].observed_axioms == [] and $saved[0].allowed_axioms == []
      and $saved[0].input.formal.imports == [] and $saved[0].verdict == "accepted"
      and (.attempts[0].script as $script | $saved[0].input.source | endswith("\n  " + $script + "\n"))
    ' "$result" >/dev/null
    if [[ $index == 1 || $index == 6 ]]; then
      if [[ -n "${GITHUB_OUTPUT:-}" ]]; then echo "chain$index=$receipt" >> "$GITHUB_OUTPUT"; fi
    fi
  else
    test ! -e "$store/attempts"
    test ! -e "$store/artifacts"
    if [[ $index == 9 ]]; then
      test "$rc" = 0
      jq -e '.verdict == "falsified" and .falsification[1].n == 1' "$result"
    else
      test "$rc" = 1
      jq -e '.verdict == "overflow" and .falsification == null' "$result"
    fi
  fi
  jq -c --argjson id "$index" '{chain: $id, verdict, script: .attempts[0].script}' "$result" \
    | tee -a "$out/summary.jsonl"
done < experiments/PL-3.4/chain.jsonl
test "$index" = 11

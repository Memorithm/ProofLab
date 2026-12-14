#!/usr/bin/env bash
# Paired development checks. Keep raw inputs, plans, failures and receipts.
set -euo pipefail
out="$PROOFLAB_LOG_DIR/dynamic"
mkdir "$out"
questions=experiments/PL-3.4/dynamic.jsonl
echo '5bfc50e37f9856d270447a42a5f8829f0d8575ac9f5d8b42d2ad29ddcdd78599  experiments/PL-3.4/dynamic.jsonl' | sha256sum --check
id=0
while IFS= read -r question; do
  id=$((id + 1))
  input="$out/q$id.json"
  printf '%s\n' "$question" > "$input"
  hash=$(sha256sum "$input" | cut -d' ' -f1)
  orders=(chain dynamic)
  if ((id % 2 == 0)); then orders=(dynamic chain); fi
  for order in "${orders[@]}"; do
    store="$out/q$id-$order"
    rc=0
    target/debug/prooflab search-nat --input "$input" --store "$store" --order "$order" \
      --max-attempts 2 --revision "$PROOFLAB_TEST_REVISION" > "$store.json" || rc=$?
    result="$store/result.json"
    plan="$store/plan.json"
    jq -e --arg sha "$hash" --arg order "$order" --arg revision "$PROOFLAB_TEST_REVISION" \
      --slurpfile original "$input" '
      .question == $original[0] and .input_sha256 == $sha and .revision == $revision
      and .order == $order and .probe_count == 8 and .max_attempts == 2
      and .timeout_ms == 30000 and .imports == [] and .allowed_axioms == []
      and (if $order == "dynamic" then
        .graph.left == .question.left and .graph.right == .question.right
        and (.graph.nodes | length) <= 32 and (.graph.edges | length) <= 64
      else .graph == null end)' "$plan" >/dev/null
    jq -e --slurpfile saved "$result" '.search == $saved[0]' "$store.json" >/dev/null
    count=$(jq -er '.attempts | length' "$result")
    test "$count" -le 2
    for ((i=0; i<count; i++)); do
      attempt="try-$((i+1))"
      record="$store/attempts/$attempt/record.json"
      receipt=$(sha256sum "$record" | cut -d' ' -f1)
      jq -e --argjson i "$i" --arg receipt "$receipt" --arg attempt "$attempt" \
        --slurpfile journal "$record" --slurpfile plan "$plan" '
        $journal[0] as $j | .attempts[$i] as $t |
        $t.script == $plan[0].queue[$i] and $t.record.receipt_sha256 == $receipt
        and $j.attempt == $attempt and $t.record.attempt == $attempt
        and $j.input.claim == $plan[0].claim and $j.input.revision == $plan[0].revision
        and $j.verdict == $t.record.verdict and $j.allowed_axioms == []
        and $j.cpu_usec == $t.record.cpu_usec and $j.cpu_usec > 0
        and $j.memory_peak_bytes == $t.record.memory_peak_bytes and $j.memory_peak_bytes > 0
        and (if $j.verdict == "accepted" then
          $j.observed_axioms == [] and $j.proof_id != null and $t.record.proof_id_hex != null
        else $j.verdict == "rejected" and $j.proof_id == null and $t.record.proof_id_hex == null end)
      ' "$result" >/dev/null
    done
    if ((id >= 11)); then
      test "$rc" = 0
      test ! -e "$store/attempts"
      jq -e --argjson n "$((id-11))" '.verdict == "falsified" and .remaining == 2
        and .attempts == [] and .falsification[1].n == $n' "$result" >/dev/null
    else
      jq -e --argjson rc "$rc" '(.probes|length) == 8 and .falsification == null
        and (.attempts|length) + .remaining == 2
        and all(.attempts[:-1][]; .record.verdict == "rejected")
        and (if .verdict == "accepted" then $rc == 0 and .attempts[-1].record.verdict == "accepted"
          else .verdict == "exhausted" and $rc == 1 and .remaining == 0
            and .attempts[-1].record.verdict == "rejected" end)' "$result" >/dev/null
    fi
    if [[ $order == dynamic && $id -le 8 ]]; then
      jq -e '.verdict == "accepted" and .remaining == 1' "$result" >/dev/null
      if [[ $id == 2 || $id == 5 ]]; then
        if [[ -n "${GITHUB_OUTPUT:-}" ]]; then echo "dynamic$id=$receipt" >> "$GITHUB_OUTPUT"; fi
      fi
    fi
    jq -c --argjson id "$id" --arg order "$order" '{
      id: $id, order: $order, verdict, calls: (.attempts|length),
      rejected: ([.attempts[]|select(.record.verdict == "rejected")]|length),
      cpu_usec: ([.attempts[].record.cpu_usec]|add // 0),
      peak_bytes: ([.attempts[].record.memory_peak_bytes]|max)
    }' "$result" >> "$out/rows.jsonl"
  done
done < "$questions"
test "$id" = 12
jq -es '
  def totals($order): map(select(.order == $order)) |
    {accepted: [ .[]|select(.verdict == "accepted")|.id ]|sort,
     exhausted: [ .[]|select(.verdict == "exhausted")|.id ]|sort,
     falsified: [ .[]|select(.verdict == "falsified")|.id ]|sort,
     calls: (map(.calls)|add), rejected: (map(.rejected)|add),
     cpu_usec: (map(.cpu_usec)|add), peak_bytes: (map(.peak_bytes)|max)};
  if length != 24 or (unique_by([.id,.order])|length) != 24 then error("incomplete matrix") else
    totals("chain") as $a | totals("dynamic") as $b |
    {chain:$a, dynamic:$b, gains:($b.accepted - $a.accepted), losses:($a.accepted - $b.accepted)}
  end' "$out/rows.jsonl" > "$out/report.json"
jq -c . "$out/report.json"

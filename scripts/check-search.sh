#!/usr/bin/env bash
# Public PL-3.4 controls only. Use the same isolated runner as PL-3.1.
set -euo pipefail
out="${PROOFLAB_LOG_DIR:?}/search"
mkdir "$out"
cargo +1.98.1 build --locked -p prooflab-cli --bin prooflab
for problem in addition definition square double; do
  jq -ec --arg problem "$problem" '.[$problem]' experiments/PL-3.4/questions.json > "$out/$problem.json"
  for order in rfl-first comm-first structural; do
    store="$out/$problem-$order"
    rc=0
    target/debug/prooflab search-nat --input "$out/$problem.json" --store "$store" \
      --order "$order" --revision "${PROOFLAB_TEST_REVISION:?}" > "$store.json" || rc=$?
    test "$rc" -le 1
    jq -e --slurpfile saved "$store/result.json" '.search == $saved[0]' "$store.json" >/dev/null
    jq -c --arg name "$problem" --arg order "$order" '{
      problem: $name, order: $order, verdict, remaining,
      trials: [.attempts[] | {script, wall_ms, verdict: .record.verdict}]
    }' "$store/result.json" | tee -a "$out/comparison.jsonl"
    case "$problem-$order" in
      addition-*|definition-*|double-structural)
        test "$rc" = 0
        jq -e '.verdict == "accepted" and (.probes|length) == 8
          and (.attempts[-1].record.proof_id_hex != null)
          and all(.attempts[:-1][]; .record.verdict == "rejected" and .record.proof_id_hex == null)
          and (.attempts|length) + .remaining == 3' "$store/result.json" >/dev/null ;;
      square-*)
        test "$rc" = 0
        test ! -e "$store/attempts"
        jq -e '.verdict == "falsified" and .falsification[1].n == 2
          and .attempts == [] and .remaining == 3' "$store/result.json" >/dev/null ;;
      double-*)
        test "$rc" = 1
        test ! -e "$store/artifacts"
        jq -e '.verdict == "exhausted" and .remaining == 0 and (.attempts|length) == 3
          and all(.attempts[]; .record.verdict == "rejected" and .record.proof_id_hex == null)' \
          "$store/result.json" >/dev/null ;;
    esac
  done
done
jq -es 'length == 12 and ([.[] | .trials | length] == [2,1,1,1,3,1,0,0,0,3,3,1])' "$out/comparison.jsonl"
receipt=$(jq -er '.attempts[1].record.receipt_sha256' "$out/addition-rfl-first/result.json")
[[ "$receipt" =~ ^[0-9a-f]{64}$ ]]
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
  echo "search_receipt=$receipt" >> "$GITHUB_OUTPUT"
fi

# Outside the three measured orders, truncate a known two-step success.
rc=0
target/debug/prooflab search-nat --input "$out/addition.json" --store "$out/limited" \
  --max-attempts 1 --revision "$PROOFLAB_TEST_REVISION" > "$out/limited.json" || rc=$?
test "$rc" = 1
jq -e '.search.verdict == "exhausted" and .search.remaining == 0
  and (.search.attempts|length) == 1 and .search.attempts[0].record.verdict == "rejected"' \
  "$out/limited.json"
test ! -e "$out/limited/attempts/try-2"
test ! -e "$out/limited/artifacts"

# Direction, factor position and budget controls outside the comparison.
jq '{left: .right, right: .left}' "$out/double.json" > "$out/forward.json"
jq '.right.Bin = ["Mul","Var",{"Const":2}]' "$out/double.json" > "$out/right.json"
jq '{left: .right, right: .left}' "$out/right.json" > "$out/back.json"
jq '.right.Bin[1].Const = 3' "$out/double.json" > "$out/triple.json"
for name in forward right back triple cutoff; do
  file="$out/$name.json"
  limit=3
  if [[ "$name" == cutoff ]]; then
    file="$out/right.json"
    limit=1
  fi
  rc=0
  target/debug/prooflab search-nat --input "$file" --store "$out/check-$name" \
    --order structural --max-attempts "$limit" --revision "$PROOFLAB_TEST_REVISION" \
    > "$out/check-$name.json" || rc=$?
  result="$out/check-$name/result.json"
  case "$name" in
    cutoff)
      test "$rc" = 1
      jq -e '.verdict == "exhausted" and .remaining == 0' "$result"
      test ! -e "$out/check-$name/attempts/try-2" ;;
    triple)
      test "$rc" = 0
      jq -e '.verdict == "falsified" and .falsification[1].n == 1' "$result"
      test ! -e "$out/check-$name/attempts" ;;
    *)
      test "$rc" = 0
      expected=2
      if [[ "$name" == forward ]]; then expected=1; fi
      jq -e --argjson count "$expected" '.verdict == "accepted"
        and (.attempts|length) == $count and .attempts[-1].record.proof_id_hex != null' "$result" ;;
  esac
  printf 'PL-3.4 %s: %s\n' "$name" "$(jq -r '.verdict' "$result")"
done

double=$(jq -er '.attempts[0].record.receipt_sha256' "$out/double-structural/result.json")
[[ "$double" =~ ^[0-9a-f]{64}$ ]]
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
  echo "double_receipt=$double" >> "$GITHUB_OUTPUT"
fi

# Separate public composition control. Each call starts a fresh process.
printf '%s\n' '{"left":{"Bin":["Add",{"Const":0},"Var"]},"right":{"Bin":["Mul",{"Const":1},"Var"]}}' > "$out/bridge.json"
jq '.right.Bin[1].Const = 2' "$out/bridge.json" > "$out/false-bridge.json"
bridge() {
  local name=$1 input=$2 budget=$3
  shift 3
  target/debug/prooflab search-nat --input "$out/$input.json" --store "$out/$name" \
    --order compose --max-attempts "$budget" --revision "$PROOFLAB_TEST_REVISION" "$@"
}
bridge counter false-bridge 2 > "$out/counter.json"
jq -e '.search.verdict == "falsified" and .search.falsification[1].n == 1' "$out/counter.json"
test ! -e "$out/counter/attempts"
bridge continuous bridge 2 > "$out/continuous.json"
rc=0
bridge resumed bridge 2 --step > "$out/paused.json" || rc=$?
test "$rc" = 1
store="$out/resumed"
test ! -e "$store/result.json"
jq -e '(.ok|not) and .search.verdict == "paused" and .search.remaining == 1
  and .search.attempts[0].record.verdict == "rejected"' "$out/paused.json"
digest=$(jq -er '.search.checkpoint_sha256' "$out/paused.json")
[[ "$digest" =~ ^[0-9a-f]{64}$ ]]
refuse() {
  if bridge resumed "$@" > "$out/refusal.json" 2>&1; then exit 1; fi
  test ! -e "$store/attempts/try-2"
  test ! -e "$store/used-$digest"
  test ! -e "$store/result.json"
}
refuse bridge 3 --resume "$digest"
refuse false-bridge 2 --resume "$digest"
refuse bridge 2 --resume "$(printf '%064d' 0)"
for file in "$store/pause-$digest.json" "$store/attempts/try-1/record.json" "$store/probes.json"; do
  cp "$file" "$file.bak"
  printf ' ' >> "$file"
  refuse bridge 2 --resume "$digest"
  mv "$file.bak" "$file"
done
bridge resumed bridge 2 --resume "$digest" > "$out/resumed.json"
if bridge resumed bridge 2 --resume "$digest" > "$out/reuse.json" 2>&1; then exit 1; fi
test ! -e "$store/attempts/try-3"
jq -e --slurpfile prior "$out/paused.json" --slurpfile full "$out/continuous.json" '
  def trace: [.attempts[] | [.script, .record.verdict]];
  .verdict == "accepted" and .remaining == 0 and .attempts[0] == $prior[0].search.attempts[0]
  and trace == ($full[0].search | trace) and trace == [
    ["rfl","rejected"],["exact Eq.trans (Nat.zero_add n) (Nat.one_mul n).symm","accepted"]]
  and .attempts[1].record.proof_id_hex != null' "$store/result.json"
compose=$(jq -er '.attempts[1].record.receipt_sha256' "$store/result.json")
[[ "$compose" =~ ^[0-9a-f]{64}$ ]]
printf 'PL-3.4 composition: continuous = resumed, rejected then accepted, 0 remaining\n'
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
  echo "compose_receipt=$compose" >> "$GITHUB_OUTPUT"
fi

# A second pause must retain both previous rejections and end at the cap.
more=()
for index in 1 2 3; do
  rc=0
  target/debug/prooflab search-nat --input "$out/double.json" --store "$out/chain" \
    --revision "$PROOFLAB_TEST_REVISION" --order rfl-first --step "${more[@]}" \
    > "$out/step-$index.json" || rc=$?
  test "$rc" = 1
  jq -e --argjson n "$index" '.search | (.attempts|length) == $n and .remaining == 3-$n
    and all(.attempts[]; .record.verdict == "rejected")' "$out/step-$index.json"
  if [[ "$index" != 3 ]]; then
    next=$(jq -er '.search | select(.verdict == "paused") | .checkpoint_sha256' "$out/step-$index.json")
    more=(--resume "$next")
  fi
done
jq -e --slurpfile first "$out/step-1.json" --slurpfile second "$out/step-2.json" '
  .verdict == "exhausted" and .remaining == 0 and .checkpoint_sha256 == null
  and .attempts[:1] == $first[0].search.attempts and .attempts[:2] == $second[0].search.attempts' \
  "$out/chain/result.json"
test ! -e "$out/chain/attempts/try-4"
printf 'PL-3.4 chained resume: paused, paused, exhausted\n'

# Report actual isolated work. A probe-only result has no measured peak.
for name in {addition,definition,square,double}-{rfl-first,comm-first,structural} continuous resumed counter chain; do
  store="$out/$name"
  result="$store/result.json"
  count=$(jq -er '.attempts | length' "$result")
  for ((i=0; i<count; i++)); do
    journal="$store/attempts/try-$((i+1))/record.json"
    jq -e --argjson i "$i" --slurpfile saved "$journal" '
      def positive: type == "number" and . > 0 and . == floor;
      .attempts[$i].record |
        (.cpu_usec | positive) and (.memory_peak_bytes | positive)
        and .cpu_usec == $saved[0].cpu_usec
        and .memory_peak_bytes == $saved[0].memory_peak_bytes
    ' "$result" >/dev/null
  done
  jq -ec --arg name "$name" '{
    search: $name, verdict, calls: (.attempts | length),
    cpu_usec: ([.attempts[].record.cpu_usec] | add // 0),
    memory_peak_bytes: ([.attempts[].record.memory_peak_bytes] | max)
  }' "$result" | tee -a "$out/resources.jsonl"
done
jq -es 'length == 16 and ([.[].calls] | add) == 23
  and all(.[] | select(.verdict == "falsified");
    .calls == 0 and .cpu_usec == 0 and .memory_peak_bytes == null)' "$out/resources.jsonl"

bash scripts/check-interruption.sh

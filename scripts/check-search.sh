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
jq -es 'length == 12 and ([.[] | .trials | length] == [2,1,1,1,3,2,0,0,0,3,3,1])' "$out/comparison.jsonl"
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

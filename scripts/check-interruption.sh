#!/usr/bin/env bash
# Only signal the child spawned here, never a PID read from a journal.
set -euo pipefail
out="$PROOFLAB_LOG_DIR/search"
root="$PROOFLAB_CGROUP_ROOT"
for limit in 3 1; do
  index=2
  if [[ $limit == 1 ]]; then index=1; fi
  store="$out/crash-$limit"
  cmd=(target/debug/prooflab search-nat --input "$out/definition.json" --store "$store"
       --revision "$PROOFLAB_TEST_REVISION" --order comm-first)
  "${cmd[@]}" --max-attempts "$limit" --journal > "$store.stdout" 2> "$store.receipts" &
  child=$!
  trap 'kill -KILL "$child" 2>/dev/null || true' EXIT
  group=
  for ((poll=0; poll<1500; poll++)); do
    if grep -q "^PL34_JOURNAL try-$index " "$store.receipts" 2>/dev/null; then
      for candidate in "$root/prooflab-$child-"*; do
        if grep -qx 'populated 1' "$candidate/cgroup.events" 2>/dev/null; then
          kill -STOP "$child"
          group=$candidate
          break 2
        fi
      done
    fi
    sleep 0.02
  done
  test -n "$group"
  digest=$(awk -v id="try-$index" '$2 == id {print $3}' "$store.receipts")
  [[ "$digest" =~ ^[0-9a-f]{64}$ ]]
  run=("${cmd[@]}" --max-attempts "$limit" --recover "$digest")
  if "${run[@]}" > "$store.concurrent" 2>&1; then exit 1; fi
  test ! -e "$store/recovered.json"
  kill -KILL "$child"
  rc=0
  wait "$child" || rc=$?
  trap - EXIT
  test "$rc" = 137
  for ((poll=0; poll<1500; poll++)); do
    if grep -qx 'populated 0' "$group/cgroup.events"; then break; fi
    sleep 0.02
  done
  grep -qx 'populated 0' "$group/cgroup.events"
  test ! -e "$store/attempts/try-$index/record.json"
  if "${cmd[@]}" --max-attempts 2 --recover "$digest" > "$store.budget" 2>&1; then exit 1; fi
  if "${cmd[@]}" --max-attempts "$limit" --recover "$(printf '%064d' 0)" > "$store.bad" 2>&1; then exit 1; fi
  journal="$store/journal-$digest.json"
  cp "$journal" "$journal.bak"
  printf ' ' >> "$journal"
  if "${run[@]}" > "$store.altered" 2>&1; then exit 1; fi
  mv "$journal.bak" "$journal"
  pending="$store/attempts/try-$index/pending.json"
  touch "$pending"
  if "${run[@]}" > "$store.pending" 2>&1; then exit 1; fi
  rm "$pending"
  test ! -e "$store/recovered.json"
  test ! -e "$store/result.json"

  rc=0
  "${run[@]}" > "$store.json" || rc=$?
  jq -e --arg digest "$digest" --arg attempt "try-$index" --slurpfile saved "$journal" '
    .remaining == 0 and .interrupted.attempt == $attempt
    and .interrupted.journal_sha256 == $digest
    and .attempts[:($saved[0].prefix|length)] == $saved[0].prefix
    and all(.attempts[]; .record.attempt != $attempt)' "$store/result.json"
  if [[ $limit == 3 ]]; then
    test "$rc" = 0
    jq -e '.verdict == "accepted" and (.attempts|length) == 2
      and .attempts[0].record.verdict == "rejected"
      and .attempts[1].record.attempt == "try-3"
      and .attempts[1].script == "rfl" and .attempts[1].record.proof_id_hex != null' "$store/result.json"
    jq -e '.observed_axioms == [] and .verdict == "accepted"' "$store/attempts/try-3/record.json"
  else
    test "$rc" = 1
    jq -e '.verdict == "incident" and .attempts == []' "$store/result.json"
    test ! -e "$store/artifacts"
  fi
  if "${run[@]}" > "$store.reuse" 2>&1; then exit 1; fi
  test ! -e "$store/attempts/try-$((limit+1))"
  test ! -e "$store/attempts/try-$index/record.json"
  mv ".prooflab-obligation-$child.lean" "$store/interrupted.lean"
  rmdir "$group"
  printf 'PL-3.4 SIGKILL attempt=%s limit=%s verdict=%s remaining=0\n' "$index" "$limit" "$(jq -r .verdict "$store/result.json")"
done

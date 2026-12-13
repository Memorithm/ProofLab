# prooflab-cli

Run the examples from the workspace root with the Rust toolchain from CI.
Cargo selects `prooflab` by default. Select the execution importer explicitly.

See the [isolated obligation guide](../../docs/PL31_OBLIGATIONS.md) for
`verify-obligation` and `replay-obligation`. These commands require Linux,
the pinned project and a delegated cgroup. Each records a distinct attempt.

## Checks with no Lean installation

```bash
cargo run --locked -p prooflab-cli -- --help
cargo run --locked -p prooflab-cli --bin prooflab-ingest-execution -- --help
cargo run --locked -p prooflab-cli -- falsify
cargo run --locked -p prooflab-cli -- inspect --kind riemann-stub-manifest \
  --input experiments/PL-2.0/fixtures/riemann_stub_manifest.json
cargo run --locked -p prooflab-cli -- inspect --kind tdi-stub-manifest \
  --input experiments/PL-2.0/fixtures/tdi_stub_manifest.json
```

Expect five distinct falsifications with proof search blocked. Each public
stub manifest yields four observations and no proof.

## Repository controls with Lean

After `lake build`, use the checked-out revision for both controls.

```bash
export PROOFLAB_TEST_REVISION="$(git rev-parse HEAD)"
cargo run --locked -p prooflab-cli -- verify-corpus --repo-root . --prooflab-revision "$PROOFLAB_TEST_REVISION"
cargo run --locked -p prooflab-cli -- minimize --repo-root . --prooflab-revision "$PROOFLAB_TEST_REVISION"
```

## From bench evidence to an obligation

Supply a content-addressed `claim.json` for `forall n : Nat, n = n`, the TDI
export and its matching payload, and a `formal.json` bound to that claim.
Use fresh output paths. Each step reads the previous step's output.

```bash
cargo run --locked -p prooflab-cli -- ingest-bench-export \
  --claim claim.json \
  --manifest tdi-export.json \
  --entry-id run-17 \
  --payload artifacts/run-17.bin \
  --observation-output observation.json \
  --evidence-output evidence.json
cargo run --locked -p prooflab-cli -- inspect --kind observation --input observation.json
cargo run --locked -p prooflab-cli -- promote \
  --claim claim.json \
  --evidence evidence.json \
  --statement-sketch "n = n" \
  --assumption "n : Nat" \
  --authority agent \
  --promoter-id agent-42 \
  --rationale "check the observed identity" \
  --output conjecture.json
cargo run --locked -p prooflab-cli -- formalize \
  --conjecture conjecture.json \
  --formal formal.json \
  --authority agent \
  --formalizer-id agent-43 \
  --rationale "translate candidate into Lean" \
  --output obligation.json
```

## Reproduce a trusted repository control

Supply the accepted artifact, observed environment lock, matching formal
statement and original trusted Lean source. The first command checks integrity
and the environment binding. The second also invokes Lean. Keep generated and
third-party sources out of this supervised path.

```bash
cargo run --locked -p prooflab-cli -- reproduce --artifact artifact.json --lock lock.json
cargo run --locked -p prooflab-cli -- reproduce --artifact artifact.json --lock lock.json \
  --formal formal.json --source ProofLab/Corpus/NatIdentity.lean
```

The [guide tests](tests/guide.rs) run the binaries with temporary inputs.
Run `cargo test --locked -p prooflab-cli --test guide` for the offline examples.
With the revision exported and Lean built, also run
`cargo test --locked -p prooflab-cli --test guide -- --ignored --nocapture`.

## Trust notes

- Lean remains the sole `PROVED` authority.
- `falsify` records `FALSIFIED` only and never invokes Lean.
- `reproduce` success is integrity/environment confirmation (optional Lean re-check); it does not authorize `PROVED`.
- `minimize` records `Removable` / `RemovalRejected` only; rejection is not a necessity claim.
- `inspect` is read-only over PL-2.0 evidence / stub-manifest JSON; it never seals `PROVED` (even for accepting `KernelResult`).
- `promote` creates `ConjectureCandidate` only through explicit `PromotionMeta`; it never proves anything.
- `formalize` creates `ProofObligation` only through explicit `FormalizationMeta`; it does not run Lean or imply acceptance.
- `ingest-bench-export` binds one revision-pinned bench entry to a claim and emits only `Observation` + `EvidenceClaim`; optional `--payload` verification must match the manifest SHA-256.

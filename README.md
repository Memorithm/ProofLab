# ProofLab

ProofLab is an experimental research bench for **autonomous formal mathematical discovery**.

**Development plan** · [Feuille de route PL-3 (français)](docs/FEUILLE_DE_ROUTE_PL3.md) — milestones, acceptance criteria and the first FEP pilot.

Its target loop is:

```text
OBSERVATION -> CONJECTURE -> FORMALIZATION -> FALSIFICATION -> PROOF -> MINIMIZATION -> GENERALIZATION
```

The project is deliberately stricter than an ordinary benchmark harness. Numerical evidence, symbolic manipulation, solver output, search success, or an LLM assertion may motivate a theorem, but none of them establishes proof status. A claim becomes `PROVED` only after the configured trusted proof kernel accepts a machine-checkable proof under a recorded environment.

## Initial trusted environment

The bootstrap uses:

- Lean `v4.33.1` (Lean commit `819816b2e0a3bf405af45ae5c7af2491d8f5bee6`);
- mathlib `v4.33.1`, pinned by commit `0df444a360eaa60ab8c11dca51a86af692955474`.

The initial proof kernel is Lean. The architecture must permit future proof backends without weakening the Lean verification path.

## Architecture

```text
ProofLab/
  crates/
    prooflab-core/       claim identity, lifecycle, reproducibility, env lock / reproduce, cheap falsify, typed evidence + Riemann/TDI stub adapters (PL-2.0)
    prooflab-lean/       trusted Lean invocation boundary (lock-aware verify/reproduce, corpus, false conjectures, minimize)
    prooflab-store/      content-addressed proof artifact store + provenance queries
    prooflab-fs-store/   durable filesystem backend for verified proofs
    prooflab-cli/        thin `prooflab` UX/agent entry (reproduce/falsify/verify-corpus/minimize/inspect)
  ProofLab/
    Core/                Lean definitions and trusted smoke fixtures
    Corpus/              PL-1.0 known-theorem + PL-1.2 minimization fixtures
    Descriptive/         finite-model-theory and descriptive-complexity substrate
  experiments/           preregistered/calibration research artifacts
  adapters/              SciRust/TDI/Riemann bridges (Riemann/TDI stubs → core bench_adapter)
  docs/
```

Do not create crates merely to fill the diagram. Add responsibilities only when they have executable contracts and tests.

## Trust model

Proof status and reproducibility are separate dimensions.

A run may be `L3` bit-reproducible and still compute a false statement. Conversely, successful Lean verification is a mathematical status; the corresponding environment and artifact still need reproducibility metadata.

The end-to-end trust path is:

```text
Observation -> EvidenceClaim -> PromotionMeta -> ConjectureCandidate -> FormalizationMeta -> ProofObligation
Claim -> (cheap falsify?) -> FormalStatement -> VerificationJob -> Lean -> KernelResult -> ProofArtifact
```

Cheap falsification may terminate at `FALSIFIED` before proof search. Empirical / solver evidence may motivate conjectures but cannot seal proof status. Only Lean acceptance (via `AcceptedKernel` / `ProofArtifact::new_verified`) seals `PROVED`.

### Lean process resource boundary

The Rust-to-Lean boundary supervises each invocation with explicit wall-clock,
stdout, stderr, process-group termination and post-termination drain budgets.
Timeout, ordinary rejection, signal termination, launch failure and incomplete
capture remain distinct fail-closed outcomes. The exact supervisor limits are
embedded in the content-addressed invocation contract and retained with the
raw process result. On Unix, descendants in the
dedicated process group are terminated after both timeout and normal parent
exit before output is accepted. The current fail-closed implementation requires
Unix process and nonblocking-pipe primitives; non-Unix invocation is rejected as
unsupported rather than making a weaker process-tree or drain guarantee.

The default `verify_file` path remains resource supervision, not an OS security
sandbox. Generated or third-party Lean must use `verify_untrusted_file`,
`verify_untrusted_job` or `verify_untrusted_obligation`. Those entrypoints fail
closed unless the caller configures `BubblewrapIsolation` with absolute,
verified `prlimit` executable, an administrator-owned setuid-root Bubblewrap
helper, the exact read-only Lean runtime roots and a dedicated cgroup v2
subtree delegated exclusively to ProofLab. The delegated root must expose and
enable the `cpu`, `memory` and `pids` controllers; the cgroup filesystem root is
refused. The service process must already run inside that delegation (or be
placed there by its service manager), so it can move children without gaining
privilege. A fresh leaf is configured and read back for every invocation. The
launcher uses a reserved failure status for pre-Lean cgroup placement, which is
classified as unknown infrastructure failure rather than a Lean rejection.
Cleanup kills residual descendants and waits a bounded interval for
`populated 0` before removing the leaf. The Linux
backend creates fresh mount, PID, IPC, UTS, cgroup and network namespaces,
drops capabilities, exposes only read-only system/runtime/project trees plus a
private writable `/tmp`, applies aggregate memory, PID and CPU bandwidth budgets
with cgroup v2, and retains per-process CPU, address-space, PID, file-size and
descriptor limits with `prlimit`. Untrusted source files are read through a
separate `max_source_bytes` admission limit before allocation and then sealed
into the namespace as immutable bytes. Lean runs with an explicit worker-count
bound (`max_lean_threads=1` by default), so the runtime cannot derive an
unbounded pool from host CPU count. The independent process-group,
wall-clock, bounded-output and drain controls remain active outside the
namespace. Every isolation policy and budget is embedded in the
content-addressed invocation contract, so a supervised-only job or an older
isolation contract cannot be replayed under the stronger policy.

Proof promotion also requires an explicit Lean declaration name and an
explicit axiom allowlist in the content-addressed invocation contract. The
boundary re-elaborates the complete source in a fresh Lean process with
`#print axioms <declaration>` appended, refuses `sorryAx` unconditionally, and
refuses every reported axiom absent from the allowlist. Missing declarations,
incomplete imports, missing/ambiguous audit output, and legacy jobs without a
theorem policy fail closed before a `ProofArtifact` can be emitted. The CI
suite includes negative controls for `sorry`, an added `axiom False`, and an
incomplete import.

## SciRust / SOS reuse

ProofLab selectively reuses ideas and, where appropriate, code from the SciRust/SOS research substrate instead of rebuilding generic scientific infrastructure.

The initial audited upstream reference is:

`Memorithm/SciRust@267af914bd4a72af531c3d22afd222dd62bd3a70`

Priority reuse areas are canonical content addressing, determinism metadata, reproducibility/environment records, content-addressed storage, provenance DAGs, and run/reproduction contracts. ProofLab retains ownership of formal-claim semantics, Lean integration, counterexamples, proof artifacts, theorem dependency semantics, minimization, and generalization.

See `docs/SCIRUST_REUSE.md` and `AGENTS.md`.

## Validation

Start with the [PL-3.0 clean checkout guide](docs/PL3_DEMARRAGE.md) and
[CLI examples](crates/prooflab-cli/README.md). Fetch the locked dependencies
before running the combined checks. These commands exercise trusted controls.
The [Linux CI](.github/workflows/ci.yml) also qualifies the isolation backend.

Rust:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Lean:

```bash
lake build
```

Combined:

```bash
bash scripts/check.sh
```

## Research status

ProofLab is beyond its original PL-0 bootstrap, but it remains a research substrate rather than a source of new complexity-theoretic claims.

Current substrate includes:

- stable claim/formal-statement/proof-artifact and reproducibility types;
- the configured Lean verification boundary and fresh-kernel qualification path;
- PL-1.0 known-theorem corpus orchestration (verification correctness only; no novelty claims);
- PL-1.1 controlled false-conjecture falsification (cheap Nat counterexamples block proof-search promotion; no novelty claims);
- PL-1.2 assumption minimization (automatic leave-one-out removal + Lean re-verification; no necessity-without-argument claims);
- thin `prooflab` CLI wrapping reproduce / falsify / verify-corpus / minimize / read-only inspect library APIs (no new proof authority);
- finite relational and ordered structures;
- FO syntax/evaluation with syntactic quantifier rank and distinct-variable count;
- ESO syntax/evaluation and a finite Hamiltonian-cycle calibration;
- monotone LFP syntax/evaluation with reachability and SCC controls;
- exact finite EF, pebble, and bijective-pebble game oracles;
- oblivious Weisfeiler-Leman comparison;
- deterministic CFI construction and unordered/ordered calibration utilities, including order-sensitivity searches.

These facilities are controls and calibration infrastructure. CFI, WL/pebble indistinguishability, solver output, experiments, numerical evidence, and failed counterexample searches are never promoted to proof status. Only an artifact accepted by the configured formal kernel may be classified as `PROVED`.

The PL-DC programme uses this substrate to study finite ordered FO/ESO/LFP, model-comparison games, CFI calibration, and order robustness. It does **not** claim a proof of `P = NP`, `P != NP`, Immerman-Vardi, Fagin's theorem, or a new lower bound merely from finite experiments.

## Non-claims

ProofLab does not claim that:

- numerical evidence is proof;
- absence of a found counterexample establishes truth;
- an LLM can certify a theorem;
- an external solver result is automatically kernel-verified;
- CFI, WL, EF, pebble-game, or order-sensitivity calibration establishes `P = NP` or `P != NP`;
- the current substrate is itself a novel theorem-proving algorithm;
- reproducing known theorems in the PL-1.0 corpus establishes mathematical novelty;
- rejecting controlled false conjectures in PL-1.1 establishes discovery capability or completeness of falsification;
- any future result generalizes beyond its recorded assumptions and proof artifact.

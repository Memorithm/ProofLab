# PL-3.0 — Rejouer les contrôles depuis un dépôt propre

Ce parcours vérifie les exemples publics de ProofLab. Réserver les sources
externes ou générées au parcours isolé de PL-3.1. Les tests de ce guide ne
donnent aucune autorisation de traiter de telles sources.

## 1. Préparer Linux

Utiliser Bash, Git, un éditeur de liens C, les utilitaires GNU usuels,
[rustup](https://rustup.rs/) et [Elan](https://github.com/leanprover/elan/releases/tag/v4.2.4).
La [CI](../.github/workflows/ci.yml) utilise Elan 4.2.4. Les téléchargements
initiaux nécessitent le réseau. Exécuter les blocs dans le même terminal
et arrêter au premier échec.

```bash
set -euo pipefail
git clone https://github.com/Memorithm/ProofLab.git
cd ProofLab
git rev-parse --verify HEAD
git status --short
rustup toolchain install 1.98.1 --profile minimal --component rustfmt --component clippy
elan toolchain install "$(cat lean-toolchain)"
cargo +1.98.1 fetch --locked
lake update
bash scripts/preflight.sh
```

Le diagnostic affiche la révision, Rust, Cargo, les outils de contrôle, Elan,
Lean, Lake et la révision de mathlib. Il vérifie les dépendances Cargo hors
ligne, [Lean 4.33.1](../lean-toolchain) et le [commit mathlib](../lakefile.lean)
`0df444a360eaa60ab8c11dca51a86af692955474`. Si une dépendance manque,
reprendre l'étape correspondante sans modifier les versions verrouillées.

## 2. Vérifier la CLI et les contrôles du dépôt

```bash
cargo +1.98.1 run --locked -p prooflab-cli -- --help
cargo +1.98.1 run --locked -p prooflab-cli --bin prooflab-ingest-execution -- --help
cargo +1.98.1 run --locked -p prooflab-cli -- falsify
bash scripts/check.sh
```

Les cinq conjectures fausses doivent avoir un témoin et bloquer la recherche
de preuve. Le [script](../scripts/check.sh) refait le diagnostic, lance le
formatage, Clippy et les tests Rust, construit le projet Lean puis appelle
`lake env leanchecker --fresh ProofLab`. Il passe la révision Git aux tests
spécialisés. Le [guide CLI](../crates/prooflab-cli/README.md) détaille les
exemples, y compris le rejeu d'un artefact accepté.

| Cible | Tests spécialisés | Résultat attendu |
|---|---:|---|
| `lean_e2e` | 2 | Preuve témoin acceptée. Fausse égalité, axiome interdit, `sorry` et import incomplet refusés. |
| `corpus_e2e` | 1 | Quatre preuves contrôlées et un échec de `decide` sans preuve. |
| `minimize_e2e` | 1 | Deux originaux vérifiés, un retrait accepté et un échec de `rfl` sans preuve. |
| `isolation_e2e` | 2 | Restrictions du système et du groupe de processus testées sur Linux. |
| `isolation_lean_e2e` | 1 | Acceptation et rejet avec Lean sous isolation sur Linux. |
| `guide` | 1 supplémentaire | Exemples CLI avec Lean et rejeu d'une preuve du corpus. |

Un échec de tactique ne démontre ni la fausseté d'un énoncé ni la nécessité
d'une hypothèse. Un signal ou un délai dépassé laisse le contrôle indécis.
Le [lanceur](../scripts/test-specialized.sh) vérifie séparément les effectifs
pour éviter une réussite sans test.

## 3. Distinguer détection et qualification de l'isolation

Sans isolation, le diagnostic ordinaire signale les prérequis absents et
autorise les seuls contrôles locaux de confiance. Pour exiger ces prérequis
avant toute tentative isolée, utiliser sur une machine préparée par l'administrateur

```bash
bash scripts/preflight.sh --require-isolation
```

Ce mode échoue sans Linux, Bubblewrap setuid appartenant à root,
`/usr/bin/prlimit` et une délégation cgroup v2 accessible désignée par
`PROOFLAB_CGROUP_ROOT` avec `cpu`, `memory` et `pids` actifs. La délégation
doit être distincte du point de montage et interdire l'écriture au groupe
et aux autres utilisateurs. Le diagnostic
ne modifie aucun privilège. La qualification effective des trois tests
d'isolation appartient aux jobs Rust et Lean de la CI qui préparent et
suppriment chacun leur propre sous-arbre. Ne pas utiliser la racine du montage.
Une qualification distante PL-3.1 via RemoteOps reste distincte.

Le [workflow d'import authentifié](../.github/workflows/bench-execution-ingest.yml)
contrôle séparément les octets archivés et la signature du dossier. Son
résultat reste une observation. Voir le [contrat d'import](BENCH_EXECUTION_INGEST.md)
et la [feuille de route](FEUILLE_DE_ROUTE_PL3.md).

La CI conserve dans `pl3-rust-<révision>-<essai>` les cinq réfutations
au format JSON et le journal de l’isolation système. L’archive
`pl3-lean-<révision>-<essai>` contient les versions observées et les
journaux des autres suites spécialisées. Ces archives documentent
l’exécution des contrôles. Elles ne constituent pas des preuves Lean.

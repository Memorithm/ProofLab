# PL-3.3 — Réfuter l'associativité sur une table finie

Le [moteur Rust](../crates/prooflab-core/src/finite_associativity.rs) vérifie que
la table de l'opération sur les entiers de 0 à n−1 contient exactement n²
entrées dans ce domaine, avec 1 ≤ n ≤ 256. La proposition inclut chaque
entrée en ordre ligne par ligne, même celles que le chercheur n'utilise pas.

## Reproduire le contrôle FEP

La [définition du sélecteur au module 4, §2](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/docs/source/FEP_niveau1_separation_exacte_K4.md)
donne le premier opérande lorsque les parités sont égales et le second sinon.
L'[exemple](../crates/prooflab-core/examples/fep_associativity.rs) construit
les seize cases par cette règle. Il ne reçoit aucun triplet en entrée.

```bash
set -euo pipefail
cargo +1.98.1 run --locked -p prooflab-core --example fep_associativity -- --replay \
  < experiments/PL-3.3/fep-associativity.json
rapport="$(mktemp)"
cargo +1.98.1 run --locked -p prooflab-core --example fep_associativity > "$rapport"
cargo +1.98.1 run --locked -p prooflab-core --example fep_associativity -- --replay < "$rapport"
cargo +1.98.1 test --locked -p prooflab-core --test finite_associativity
```

Le parcours lexicographique sans tirage aléatoire s'arrête au septième
triplet sur 64. Avec (0, 1, 2), le membre gauche vaut (0 ⋆ 1) ⋆ 2 = 1 ⋆ 2 = 2.
Le membre droit vaut 0 ⋆ (1 ⋆ 2) = 0 ⋆ 2 = 0. Le [test indépendant](../crates/prooflab-core/tests/finite_associativity.rs)
utilise aussi une table explicite et le témoin de référence (3, 0, 1) qui
donne 1 à gauche et 3 à droite. Ces contrôles sont publics et exclus des
mesures de découverte à l'aveugle.

## Interpréter le rapport

- `verify` recalcule les deux résultats pour un témoin donné, sous l'identité
  de la proposition attendue. Il accepte aussi un témoin valide plus tardif.
- `replay` part de la table et du budget détenus par l'opérateur. Il décode les
  rangs des triplets et recalcule tout le préfixe pour contrôler le premier
  témoin, la couverture et le motif d'arrêt. Le rapport seul ne fait pas foi.
- `allow_proof_search` refuse les rapports invalides et bloque la recherche
  en cas de réfutation vérifiée. Un arrêt après six triplets reste
  `Inconclusive`. Une table intégralement parcourue sans témoin donne
  `Exhausted`. Aucun des deux résultats n'accorde le statut `Proved`.

La CI compare les deux rapports au [témoin conservé](../experiments/PL-3.3/fep-associativity.json) octet par octet et joint
`fep-associativity.json` à l'archive `pl3-rust`. Ce test de régression
n'authentifie pas une observation externe et ne prouve pas la loi de sélection
à partir du déplacement cyclique. Ces deux travaux relèvent du pilote PL-3.5.

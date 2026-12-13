# PL-3.2 — Inventaire initial des contrôles publics

Le [manifeste](public-controls.json) ne contient que les contrôles connus
de la CI. Il expose les solutions et les témoins. Ne jamais le donner en
entrée à un chercheur évalué à l'aveugle. Le fichier et ses références
doivent être lus à la même révision Git. L’inventaire reprend les deux
catalogues de [ProofLab au 13 décembre 2026](https://github.com/Memorithm/ProofLab/tree/8d9adab80f8ec008ff284ecefdfe10cd87634b83/crates/prooflab-lean/src),
après intégration de la [PR #86](https://github.com/Memorithm/ProofLab/pull/86).

| Source versionnée | Entrées | Ce que l'on mesure |
|---|---:|---|
| [Corpus Lean](../../crates/prooflab-lean/src/corpus.rs) | 4 preuves fournies et 1 rejet attendu | Acceptation, rejet et contrôle des axiomes |
| [Réfutation sur les naturels](../../crates/prooflab-lean/src/false_conjectures.rs) | 5 témoins fournis | Vérification du désaccord et blocage de la recherche de preuve |

Les dix entrées représentent neuf énoncés textuellement distincts et sept
groupes de répartition dans une seule famille, l'arithmétique des naturels.
On conserve les deux exécutions de `2 + 2 = 5` pour contrôler deux parcours
différents. On les compte une seule fois dans l'inventaire des énoncés.
Les groupes suivants doivent rester indivisibles pour tout découpage futur.

| Groupe | Justification du regroupement |
|---|---|
| `sum-five` | Le rejet Lean et le témoin arithmétique concernent la même égalité fermée. |
| `successor-fixed-point` | Sur les naturels, `n + 1` est le successeur de `n`. |
| `all-zero` | Comme `n * 0 = 0`, la conclusion `n * 0 = n` se ramène à `0 = n`, symétrique de `n = 0`. |

Les quatre autres groupes ont chacun une preuve de référence. Ces choix
servent à prévenir les fuites entre ensembles. Ils ne mesurent aucune
découverte autonome. Les retraits d'hypothèses de PL-1.2 restent des essais
séparés. Aucun jeu de développement ou d'évaluation réservée n'est inclus.

## Rejouer depuis la racine

```bash
cargo +1.98.1 test --locked -p prooflab-cli --test public_inventory
```

Le [test Rust](../../crates/prooflab-cli/tests/public_inventory.rs) compare les
énoncés, hypothèses, références Lean et résultats des témoins avec les deux
catalogues. Il détecte une entrée manquante, dupliquée ou inattendue, ainsi
que la séparation d'une paire. La vérification des preuves elles-mêmes passe
par le [parcours Lean de PL-3.0](../../docs/PL3_DEMARRAGE.md).

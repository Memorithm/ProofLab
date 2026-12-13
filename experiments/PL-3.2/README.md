# PL-3.2 — Contrôles publics de vérification

## Série de 40 énoncés

Le [questionnaire](questions.json) contient les variables, les hypothèses et
la conclusion. Les [définitions](../../ProofLab/Corpus/Public/Definitions.lean)
sont les seules données Lean communes. La [clé de correction](references.json)
associe chaque identifiant à son groupe et à une preuve ou un témoin. Les
déclarations Lean portent le même identifiant dans l'espace de noms `PL32`.

| Source de référence | Domaine | Preuves attendues | Témoins attendus |
|---|---|---:|---:|
| [Arithmétique](../../ProofLab/Corpus/Public/Arithmetic.lean) | Naturels, soustraction tronquée et division entière | 4 | 4 |
| [Logique](../../ProofLab/Corpus/Public/Logic.lean) | Propositions, implication et négation | 4 | 4 |
| [Structures finies](../../ProofLab/Corpus/Public/Finite.lean) | Booléens, couples et résidus | 4 | 4 |
| [Algèbre](../../ProofLab/Corpus/Public/Algebra.lean) | Opérations modulo 3 et 4 | 4 | 4 |
| [Graphes](../../ProofLab/Corpus/Public/Graphs.lean) | Chemin et cycle orientés, étoile et clique sans boucle | 4 | 4 |

Ces contrôles élémentaires sont définis dans ce dépôt. Les huit empreintes
[SHA-256](SHA256SUMS) fixent les entrées, la clé, les définitions et les cinq
modules à la même révision. Utiliser un dépôt propre avec les fins de ligne LF.
Les dix exécutions historiques ci-dessous sont exclues du dénominateur de 40.
Le contrôle refuse les identités de proposition en double et toute répétition
textuelle de PL-1 après normalisation des espaces et de `forall`. Il ne décide
pas de l'équivalence logique. Les 18 groupes sont éditoriaux. Par exemple,
les diviseurs de zéro et la simplification multiplicative restent ensemble.

Pour `a07`, la multiplication par 2 modulo 4 donne le même résultat pour
1 et 3. Le témoin fixe donc les trois variables à 2, 1 et 3. Lean applique
l'assertion universelle à ces valeurs puis décide la contradiction, y compris
les prémisses. L'artefact porte sur la **négation** de la proposition initiale.
Le [test Rust](../../crates/prooflab-cli/tests/public_corpus.rs) contrôle les
deux identités, le type exact et les arguments du témoin avant le rejeu.
Pour les témoins sur `Fin n`, Rust vérifie que chaque valeur est strictement
inférieure à `n` et Lean exige une preuve de cette borne. Ainsi, 3 ne peut pas
être lu comme 0 dans `Fin 3`.
Chaque déclaration passe séparément par l'adaptateur de corpus et son audit
sans axiomes autorisés. Un échec laisse la ligne indécise et fait échouer le test.

### Rejouer la série publique

Depuis la racine du dépôt préparé selon le [guide](../../docs/PL3_DEMARRAGE.md),
avec les dépendances verrouillées et un dossier de sortie neuf, exécuter

```bash
set -euo pipefail
sha256sum --check experiments/PL-3.2/SHA256SUMS
cargo +1.98.1 test --locked -p prooflab-cli --test public_corpus
lake build
lake env leanchecker --fresh ProofLab
export PROOFLAB_TEST_REVISION="$(git rev-parse --verify HEAD)"
export PROOFLAB_LOG_DIR="$(mktemp -d)"
bash scripts/test-specialized.sh public_corpus
jq '.families' "$PROOFLAB_LOG_DIR/public-corpus.json"
```

La CI conserve le JSON dans l'archive `pl3-lean` avec les identités, les
témoins, les déclarations, les travaux Lean et les artefacts vérifiés. Si le
rejeu se termine avec des échecs, elle conserve le rapport de diagnostic
disponible. Une erreur de construction en amont peut empêcher tout rejeu.

Ces fichiers publics sont dédiés à la régression. Ils n'établissent aucun
taux de découverte. Pour un essai à partir des questions seules, exclure
la clé, les modules de réponses, l'import global `ProofLab`, leurs fichiers
compilés et les rapports. Aucun jeu de développement ou réservé n'est ouvert.

## Inventaire initial des contrôles publics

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

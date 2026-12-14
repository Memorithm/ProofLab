# PL-3.4 · Rechercher et rejouer un script sur les naturels

La commande [search-nat](../crates/prooflab-cli/src/obligation/search.rs)
traite une égalité universelle à une variable naturelle. Le fichier contient
uniquement `left` et `right`, deux [expressions NatExpr](../crates/prooflab-core/src/falsify.rs).
Les atomes sont `"Var"` ou `{"Const": 3}`. Chaque membre est un atome sous
`Atom`, son successeur sous `Succ`, ou une opération `Bin` sur deux atomes
avec `Add` ou `Mul`. Le moteur construit l'énoncé et les sondes à partir du
même arbre. Il n'ouvre ni clé de correction ni fichier de preuve.

## Exemple sous Linux

Utiliser le [profil d'isolation PL-3.1](PL31_OBLIGATIONS.md) avec un dépôt
préparé, une racine cgroup déléguée et un seul écrivain. Dans cette session,
depuis la racine du dépôt, exécuter

```bash
set -euo pipefail
umask 077
export PROOFLAB_LAKE_BINARY="$(elan which lake)"
export PROOFLAB_LEAN_RUNTIME_ROOT="$(dirname "$(dirname "$PROOFLAB_LAKE_BINARY")")"
bash scripts/preflight.sh --require-isolation
d="$(mktemp -d)"
jq '.addition' experiments/PL-3.4/questions.json > "$d/question.json"
cargo +1.98.1 run --locked -p prooflab-cli -- search-nat \
  --revision "$(git rev-parse --verify HEAD)" --input "$d/question.json" \
  --store "$d/search" --order rfl-first --max-attempts 3 | tee "$d/log.json"
jq -e '.search.verdict == "accepted"' "$d/log.json"
id="$(jq -er '.search.attempts[-1].record.attempt' "$d/log.json")"
receipt="$(jq -er '.search.attempts[-1].record.receipt_sha256' "$d/log.json")"
cargo +1.98.1 run --locked -p prooflab-cli -- replay-obligation \
  --store "$d/search" --from "$id" --receipt "$receipt" --attempt replay
```

Conserver le reçu indépendamment du magasin. La CI le transmet à une
nouvelle VM pour rejouer l'essai retenu sur l'addition.

## Interpréter le résultat

- `falsified` enregistre le témoin et bloque Lean. `accepted` exige une
  preuve scellée après audit de la déclaration. Ces deux résultats ont le
  code de sortie 0. Lire le verdict avant d'utiliser une preuve.
- `exhausted`, `timeout`, `overflow` et `incident` restent indécis
  et rendent le code 1. Les erreurs d'entrée ou de stockage rendent 2.
- Le magasin est neuf. `plan.json` fixe la file et le plafond. Les essais
  isolés ont chacun leur enregistrement PL-3.1. `result.json` conserve
  le bilan et le temps mural de chaque appel. Une interruption peut laisser
  un dossier incomplet. Le programme refuse de le réutiliser.
- Le profil admet les applications exactes de `Nat.add_comm` et `Nat.mul_comm`
  sur une seule ligne pour `pl34Goal (n : Nat)` sans import. Aucun texte
  de tactique n'est admis dans l'entrée JSON.

Le [protocole initial](../experiments/PL-3.4/README.md) et le
[test](../scripts/check-search.sh) détaillent les quatre contrôles publics.
Les essais ne mesurent ni la nouveauté mathématique ni la capacité à
généraliser hors de ces contrôles.

## Recherche guidée par les opérations

L'option `--order structural` utilise les opérations des deux membres pour
ordonner les trois essais. Pour le double, reprendre l'exemple ci-dessus
avec `jq '.double'`, un répertoire neuf et cet ordre. Les reçus conservent
la source exacte. Le profil de `pl34Goal` autorise aussi les applications
de [Nat.two_mul et Nat.mul_two](https://github.com/leanprover/lean4/blob/v4.33.1/src/Init/Data/Nat/Basic.lean)
dans les deux sens, sous les quatre formes fixes de la [liste autorisée](../crates/prooflab-cli/src/obligation/search.rs).
Le profil reste limité à une seule ligne pour ces lemmes.

Le [protocole complémentaire](../experiments/PL-3.4/STRUCTURAL.md) compare
trois stratégies sur quatre énoncés. La nouvelle stratégie change les
lemmes proposés. La comparaison porte donc sur la couverture à budget égal.
La CI rejoue l'addition et le double sur une VM neuve avec des reçus distincts.

## Composition et reprise par étapes

L'ordre `compose` cherche un intermédiaire commun `n` pour deux réductions
distinctes parmi `0 + n`, `n + 0`, `1 * n`, `n * 1`. Il essaie `rfl`,
puis une transitivité en inversant le second lemme, puis la commutativité
de l'addition. Ailleurs il reprend l'ordre structurel. Seules les douze
transitivités dirigées de cette grammaire sont ajoutées au profil.

Sur le poste de vérification isolé, définir `PROOFLAB_TEST_REVISION` comme
dans la CI puis utiliser un répertoire neuf en écriture exclusive.

```bash
printf '%s\n' '{"left":{"Bin":["Add",{"Const":0},"Var"]},"right":{"Bin":["Mul",{"Const":1},"Var"]}}' > bridge.json
cmd=(target/debug/prooflab search-nat --input bridge.json --store bridge-run
     --order compose --max-attempts 2 --revision "${PROOFLAB_TEST_REVISION:?}")
rc=0
"${cmd[@]}" --step > pause.json || rc=$?
test "$rc" = 1
digest=$(jq -er '.search | select(.verdict == "paused") | .checkpoint_sha256' pause.json)
"${cmd[@]}" --resume "$digest"
```

Conserver ce reçu hors du magasin. Une pause est un résultat intermédiaire
(code 1, aucun `result.json`). Elle survient uniquement après un rejet
enregistré avec du budget disponible. Répéter `--step` lors de la reprise
pour s'arrêter au rejet suivant. Le reçu engage le plan, les essais et leurs
durées. La reprise recalcule les sondes, les scripts, les tâches, les versions
et le solde. Une tentative supplémentaire ou un reçu déjà consommé bloque
la reprise. Ce mode de pause ne couvre pas une panne en plein essai.

Le [protocole](../experiments/PL-3.4/COMPOSITION.md) précise les contrôles
et le rejeu indépendant du second essai.

## Mesures par essai

Chaque vérification isolée renseigne deux champs facultatifs dans le journal
et le rapport de tentative. `cpu_usec` mesure le temps CPU cumulé du groupe
de processus en microsecondes. `memory_peak_bytes` donne le pic de mémoire
comptabilisée par ce groupe en octets, cache compris. Le lanceur isolé,
Lake et Lean sont inclus à partir de l'entrée dans le groupe. Le calcul des
sondes et le superviseur externe en sont exclus. `wall_ms` conserve sa propre
mesure de durée écoulée.

Après la sortie des descendants et avant suppression du groupe, ProofLab lit
`cpu.stat` et `memory.peak` indépendamment. Un compteur indisponible ou
invalide reste absent. La CI exige les deux sur les cas mesurés. Ces valeurs
sont liées au reçu de la tentative et conservées lors d'une reprise. Elles
ne déterminent ni la validité ni l'identité de la preuve. Un rejeu produit
ses propres mesures.

Dans l'archive Lean, `search/resources.jsonl` contient une ligne par recherche
du [contrôle de ressources](../experiments/PL-3.4/RESOURCES.md). Le temps CPU
est la somme des essais, le pic est leur maximum. Sans lancement, ce total
est nul et le pic vaut `null`. Ne pas additionner des pics mémoire ni tirer
de classement de ces exemples de développement.

## Interruption du superviseur en cours de vérification

Le mode Linux `--journal` s'utilise seul, sans `--step` ni `--resume`.
Pour chaque essai, il écrit le préfixe et la tâche préparée avant le
lancement, puis émet sur la sortie d'erreur `PL34_JOURNAL try-N SHA256`.
Conserver ce flux indépendamment du magasin. Après arrêt brutal, reprendre
la commande initiale à l'identique en remplaçant `--journal` par
`--recover SHA256` avec le dernier reçu externe. Le magasin est réservé
à un seul écrivain de confiance. Voir le [test exécutable](../scripts/check-interruption.sh).

La récupération exige le même démarrage Linux, le même répertoire cgroup,
un groupe résiduel vide du processus, la source temporaire exacte et une
réservation d'essai vide. Elle vérifie les rejets précédents, le plan, les
sondes et l'environnement avant de réserver une seule récupération.
Les restes du cgroup et la source sont conservés pour inspection. Le banc
archive la source et retire le groupe vide après validation.

Le champ `interrupted` est distinct des essais terminés dans `attempts`.
L'essai perdu consomme une place et ne reçoit ni verdict Lean ni coût
inventé. Une réussite ultérieure exige sa propre preuve vérifiée. Sans
succès après épuisement, le bilan est `incident`. Une nouvelle interruption,
un journal incomplet, une preuve en cours de publication ou l'absence des
traces requises demandent une inspection manuelle. Le [protocole](../experiments/PL-3.4/INTERRUPTION.md)
ne couvre ni redémarrage de machine ni perte du disque.

## DEV12, comparaison publique de développement

Le [protocole figé](../experiments/PL-3.4/DEV12.md) décrit les douze questions,
la rotation et les critères. Le [banc Rust](../crates/prooflab-cli/tests/dev12.rs)
transmet uniquement une paire d'arbres au chercheur. Les quatre ordres
sont ceux de la révision précédant la sélection. Aucun jeu réservé n'est ouvert.

Dans l'environnement de CI isolé, avec les mêmes variables que pour
`scripts/check-search.sh` et un dossier de journaux neuf, exécuter

```bash
cargo +1.98.1 test --locked -p prooflab-cli --test dev12 -- --include-ignored --nocapture
jq '.rows[]' "$PROOFLAB_LOG_DIR/dev12/report.json"
```

Le rapport de l'archive Lean liste les indices de 1 à 12 pour chaque issue.
Les gains et pertes portent sur les acceptations par rapport à `rfl-first`.
Les quatre réfutations communes ne comptent pas parmi les huit cibles.
Chaque dossier `qN-ordre` conserve le plan, les sondes, les diagnostics et
les reçus. Le rejeu de la question 7 pour `compose`, si elle est acceptée,
est archivé séparément sur une VM neuve. Ces contrôles ne valident pas C.

## Sélection directe et chaînes de lemmes

L'ordre `chain` ajoute une recherche en largeur sur 20 expressions et
18 égalités orientables dans les deux sens. Les six réductions de base
utilisent les éléments neutres de l'addition et de la multiplication,
ou le zéro absorbant. Deux enveloppes sont possibles pour chaque membre
de départ, `0 + (…)` et `1 * (…)`. Le format `Nested` représente
`a op (b op c)` avec les champs ordonnés opération externe, a, opération
interne, b, c. Les deux opérations sont vérifiées séparément sur les sondes.
Les formes historiques conservent leur encodage canonique. Les utilisateurs
Rust qui examinent exhaustivement `NatExpr` doivent ajouter le nouveau cas.

Une arête peut suffire. Sinon, le générateur emploie la symétrie et la
transitivité jusqu'à quatre applications de lemmes. La longueur minimale
concerne uniquement ce graphe. Le premier script proposé est suivi de deux
essais de secours tirés de `compose`. En l'absence de chemin, l'ordre
`compose` est conservé. Le noyau vérifie chaque proposition isolément.

Sur un poste de vérification préparé comme en CI, avec un magasin neuf,
utiliser le sixième cas du [protocole](../experiments/PL-3.4/CHAIN.md).

```bash
sed -n '6p' experiments/PL-3.4/chain.jsonl > chain6.json
target/debug/prooflab search-nat --input chain6.json --store chain6-run \
  --revision "${PROOFLAB_TEST_REVISION:?}" --order chain --max-attempts 1
```

Le contrôle séparé archive les reçus de la sélection directe et des chaînes.
Le cas 11 de DEV12 a guidé le développement. Il ne peut donc pas servir
à établir une capacité de généralisation de ce nouvel ordre.

## Graphe produit depuis l'énoncé

Avec `--order dynamic`, les deux membres de la question initialisent le
graphe. Le moteur instancie les lemmes de commutativité sur les opérations
binaires et applique les règles des éléments neutres et du zéro absorbant.
Il transporte aussi les égalités dans le membre droit de `a + (…)` ou
`a * (…)` grâce à `congrArg`. Le parcours s'arrête quand aucun nouveau
sommet n'est atteint. Il n'invente aucune constante intermédiaire libre.

Les limites sont 32 sommets, 64 arêtes et quatre arêtes par chemin. Le
dépassement d'une limite de construction arrête la préparation. Sans
chemin admissible, la file de `chain` reste disponible. Sinon le chemin
est proposé en premier. Les nœuds, les arêtes et les termes figurent dans
`plan.json` et sont recalculés à la reprise. Avant le rejeu, le validateur
reconstruit le terme proposé à partir de la seule égalité canonique.
Lean reste responsable de la preuve.

Pour reproduire le [contrôle apparié](../experiments/PL-3.4/DYNAMIC.md)
sur un poste isolé préparé comme la CI, partir d'un dossier de journaux
neuf à la racine du dépôt.

```bash
cargo +1.98.1 build --locked -p prooflab-cli --bin prooflab
bash scripts/check-dynamic.sh
jq . "$PROOFLAB_LOG_DIR/dynamic/report.json"
```

La comparaison concerne des cas publics choisis pour tester ces règles.
Elle ne mesure pas un taux de découverte sur des énoncés réservés.

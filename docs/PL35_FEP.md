# PL-3.5 — Pilote public FEP au module 4

Le [résultat public de Tarek Zekriti](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/results/FEP_6.0_antiassociativite_K4.txt)
indique que la loi binaire a été vérifiée sur 16 entrées. Le pilote conserve
les 311 octets UTF-8 et le saut de ligne final dans
[l'enveloppe](../experiments/PL-3.5/fep/observation.json). La révision, le
[protocole](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/verification/FEP_6.0_antiassociativite_K4.py)
et son empreinte sont fixés par [l'adaptateur](../crates/prooflab-core/src/fep.rs).
L'import vérifie les octets du résultat, sans exécuter le programme externe.
La provenance repose sur la référence Git relue et les empreintes, sans
signature de l'auteur. L'observation reste `Observed` pendant tout le parcours.

## Trois propositions distinctes

1. L'associativité est soumise au [moteur de réfutation](PL33_ASSOCIATIVITE.md).
   La table est reconstruite par déplacement cyclique sans triplet fourni.
   Un témoin vérifié bloque cette recherche de preuve. Le dossier contient
   l'énoncé, la table, le budget, le premier témoin et le statut `Falsified`.
2. Pour deux phases de même parité, [le premier opérande](../ProofLab/FEP/Same.lean)
   est sélectionné.
3. Pour deux phases de parités différentes, [le second](../ProofLab/FEP/Different.lean)
   est sélectionné.

Les deux dernières obligations portent sur toutes les paires de `Fin 4`.
La [définition Lean](../ProofLab/FEP/Phase.lean) calcule l'écart par
`(b + 4 - a) % 4` pour éviter la soustraction tronquée des naturels.
Le déplacement vaut 1 pour l'écart 1, 3 pour l'écart 3 (soit −1 modulo 4),
et zéro dans les deux autres cas. La définition ne dépend pas de la parité.
La tactique `decide` construit un terme pour chaque proposition fermée.
Pour le parcours isolé, le vérificateur remplace l'import de la définition
par ses octets exacts et soumet le tout à Lean en une seule fois.
Seuls ces deux textes complets sont admis par le profil FEP. Le hachage de
la source inclut donc la définition et ne dépend pas d'un ancien module compilé.
Seule l'acceptation du noyau sous la politique d'axiomes vide autorise
l'enregistrement d'une preuve. Le contrôle ne démontre ni l'antiassociativité
à toute arité ni un résultat de reconstruction de graphes.

## Exécuter puis rejouer à la même révision

Préparer [Linux et la délégation cgroup v2](PL31_OBLIGATIONS.md) sur un
projet de confiance. Utiliser un répertoire privé hors du projet, un seul
écrivain et un identifiant neuf à chaque rejeu.

```bash
set -euo pipefail
umask 077
export PROOFLAB_LAKE_BINARY="$(elan which lake)"
export PROOFLAB_LEAN_RUNTIME_ROOT="$(dirname "$(dirname "$PROOFLAB_LAKE_BINARY")")"
bash scripts/preflight.sh --require-isolation
lake build
REV="$(git rev-parse --verify HEAD)"
DOSSIER="$(mktemp -d)"
cargo +1.98.1 run --locked -p prooflab-cli -- fep-pilot \
  --input experiments/PL-3.5/fep/observation.json --revision "$REV" \
  --store "$DOSSIER/fep" | tee "$DOSSIER/initial.json"
RECU="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["fep"]["receipt_sha256"])' "$DOSSIER/initial.json")"
printf '%s\n' "$DOSSIER/fep" "$RECU"
```

Conserver le SHA-256 hors du magasin. Transmettre au second opérateur le
répertoire `fep` complet et le reçu par un canal indépendant. Sur la même
révision et dans l'environnement verrouillé, avec `DOSSIER` et `RECU`
renseignés comme ci-dessus, exécuter la commande suivante.

```bash
cargo +1.98.1 run --locked -p prooflab-cli -- replay-fep \
  --store "$DOSSIER/fep" --receipt "$RECU" --attempt second
```

Le rejeu reconstruit `plan.json` à partir de la source archivée et des
déclarations compilées, vérifie le témoin et rouvre les deux originaux avant
la première relance. Les nouveaux rapports sous `attempts/` référencent
les reçus parents. Le résumé du pilote `receipt.json` ne paraît qu'après
deux acceptations. Une interruption peut laisser une première preuve valide
et un second échec, sans reçu global. Le magasin reste disponible pour le
diagnostic. Ne pas réutiliser son chemin pour un nouveau pilote.

Le [test Linux](../crates/prooflab-cli/tests/fep_e2e.rs) s'exécute dans la CI.
L'archive `pl3-lean` contient le dossier `fep/` et le reçu dans `fep_e2e.log`.
Une seconde VM reçoit le SHA-256 par une sortie de job distincte de l'archive.
Elle construit le vérificateur sans `Phase.olean`, relance les deux obligations
avec le préfixe `fresh` et archive le résultat dans `pl35-replay`.
Les chemins des exécutables et les empreintes des modules doivent coïncider
pour le rejeu strict. Une reconstruction dans un autre environnement est une
nouvelle exécution. Le test automatique ne remplace pas la revue humaine du
passage de la définition FEP au théorème formel.

## Vérifier le contenu après un changement d'empreinte

Le [test de rejeu](../crates/prooflab-cli/tests/fep_e2e.rs) distingue une
empreinte périmée de deux altérations dont les empreintes ont été recalculées.
Il modifie d'abord la case `op(1,2)` pour lui donner la valeur 1. La table
diffère de celle de la proposition enregistrée. Dans un second essai
indépendant, il garde la table originale et présente le triplet
`(0,1,1)`. Les deux parenthésages valent 1. Ce triplet ne réfute rien.

Chaque essai exige le motif de refus correspondant et l'absence de nouvelle
tentative Lean. Les fichiers d'origine sont ensuite restaurés pour le rejeu
positif. Ce contrôle de cohérence complète la conservation indépendante du
reçu. Il ne garantit pas l'identité de la personne qui fournit le dossier.

## Éléments à consigner pour la décision B

- Le relecteur humain indique sa référence, la date et les révisions FEP et
  ProofLab. Il vérifie la traduction du déplacement cyclique, les deux cas
  de parité et l'ordre des arguments du témoin. Il consigne les écarts éventuels.
- Un second opérateur consigne sa référence, la provenance indépendante de
  l'empreinte, la révision, le reçu initial et les deux reçus de rejeu. Il
  rapporte les statuts de l'observation et de l'associativité, les axiomes
  observés pour chaque preuve et tout échec du rejeu.
- Pour la révision intégrée [1c2e621](https://github.com/Memorithm/ProofLab/commit/1c2e621efe9d22acadd673e913428b00e297d6f7),
  le [journal du producteur](https://github.com/Memorithm/ProofLab/actions/runs/49153078680/job/151204204552)
  donne le SHA-256 de `receipt.json`
  `d196af57d2f860018b27802e374a8f5cf5fb9bc43b1295e3282e08682e6cc882`.
  Cette empreinte ne s'applique qu'à ce dossier précis.

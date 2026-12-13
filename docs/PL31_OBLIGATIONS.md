# PL-3.1 — Une obligation préparée, deux exécutions

Le développeur fournit l'énoncé et sa traduction Lean relue. Ce premier profil
vérifie un seul théorème. Il n'effectue ni traduction automatique ni recherche
de preuve. L'exemple utilise un témoin synthétique et une preuve connue.

## Depuis une machine Linux préparée

Suivre le [guide initial](PL3_DEMARRAGE.md) dans une copie de confiance, avec
Lean construit et les dépendances verrouillées. Utiliser un compte sans secrets
et un stockage privé réservé à un seul opérateur. Le projet et les outils sont
des entrées de confiance montées en lecture seule. Seul le fichier de preuve
du dossier soumis est présenté à Lean. L'opérateur doit disposer d'un sous-arbre
cgroup v2 délégué, de son gestionnaire situé dans cette délégation et des
prérequis Bubblewrap de la CI. Ne pas lancer ces commandes depuis un dépôt tiers.

```bash
set -euo pipefail
umask 077
export PROOFLAB_LAKE_BINARY="$(elan which lake)"
export PROOFLAB_LEAN_RUNTIME_ROOT="$(dirname "$(dirname "$PROOFLAB_LAKE_BINARY")")"
bash scripts/preflight.sh --require-isolation
REV="$(git rev-parse --verify HEAD)"
DOSSIER="$(mktemp -d)"
cargo +1.98.1 run --locked -p prooflab-cli --example prepare_obligation -- "$DOSSIER/input"
cargo +1.98.1 run --locked -p prooflab-cli -- verify-obligation \
  --bundle "$DOSSIER/input" --theorem demo --revision "$REV" \
  --store "$DOSSIER/store" --attempt initial | tee "$DOSSIER/initial.json"
```

Conserver séparément le SHA-256 `verification.receipt_sha256` du rapport.
La commande suivante ouvre un nouveau processus. Elle exige le reçu conservé,
relit la preuve, vérifie les liens et les empreintes, mesure à nouveau
l'environnement et relance le noyau. Python sert uniquement à lire le JSON.

```bash
RECU="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["verification"]["receipt_sha256"])' "$DOSSIER/initial.json")"
cargo +1.98.1 run --locked -p prooflab-cli -- replay-obligation \
  --store "$DOSSIER/store" --from initial --receipt "$RECU" --attempt second
```

## Préparer une autre entrée

L'[exemple Rust](../crates/prooflab-cli/examples/prepare_obligation/bundle.rs)
produit `claim.json`, `conjecture.json`, `formal.json`, `obligation.json` et
`Proof.lean`. Recalculer les identifiants avec les constructeurs du noyau à
chaque modification. Les observations et les éléments de promotion sont à
conserver à part par leur producteur. Le vérificateur contrôle le lien de la
conjecture à l'obligation sans authentifier le producteur.

Le format accepté est volontairement étroit. La déclaration reprend les
hypothèses dans l'ordre de la revendication, avec une paire de parenthèses
par hypothèse et une conclusion sur une seule ligne. Un import explicite est
facultatif et limité à `Mathlib.Data.Nat.Basic` ou à `ProofLab.FEP.Phase`
pour le [pilote public](PL35_FEP.md). Ce dernier exige la définition compilée
dans la CLI et enregistre aussi les empreintes de la source et du module.

```lean
import Mathlib.Data.Nat.Basic
theorem demo (n : Nat) : n + 0 = n := by
  rfl
```

Écrire une à 64 lignes de tactiques avec deux espaces d'indentation. Le
[profil](../crates/prooflab-cli/src/obligation/bundle.rs) admet `rfl`,
`decide`, `trivial`, `simp`, `assumption`, `constructor` et `intro`.
La tactique `sorry` est réservée au contrôle négatif. Aucune autorisation
d'axiome n'est implicite. La liste autorisée est vide. Une seconde déclaration
ou une commande de sortie est refusée. Limite de 256 Kio par fichier d'entrée.

## Résultats, incidents et limites

- Le répertoire `attempts/<id>` est réservé avant lecture. Utiliser un nouvel
  identifiant pour chaque exécution. Le rapport donne l'empreinte des octets de
  `record.json`. Le reçu doit provenir d'un canal de confiance. Il ne remplace
  pas une signature. Le rejeu accepte uniquement une tentative réussie.
- Une tentative terminée inclut les entrées disponibles, le verrou observé,
  les empreintes des modules directs, le contrat d'invocation avec ses limites,
  la politique d'axiomes, le résultat et les diagnostics disponibles. Une erreur
  précoce peut précéder le reçu noyau. L'audit d'axiomes transmet alors son
  diagnostic. Les empreintes directes ne couvrent pas toute la fermeture
  transitive des dépendances.
- Le stockage `artifacts/` reçoit uniquement les preuves scellées. Si une panne
  laisse `pending.json` ou un répertoire sans rapport final, examiner le stockage
  avant toute nouvelle tentative. Il n'existe pas de transaction distribuée
  entre le journal et le magasin. L'original reste intact pendant le rejeu.
- Code de sortie 0 pour une acceptation, 1 pour un refus ou un incident enregistré,
  2 pour une erreur de commande ou de stockage empêchant le rapport. Une tentative
  rejetée, interrompue ou expirée ne réfute jamais un énoncé.
- La [configuration](../crates/prooflab-cli/src/obligation/runtime.rs) impose
  l'isolation Linux sans repli, 8 Gio et 1 024 processus au maximum par groupe,
  un quota de deux CPU, un seul fil Lean, un délai de 120 s par défaut abaissable
  avec `--timeout-ms` et 1 Mio par flux. Les lectures de versions et la préparation
  de l'environnement par l'opérateur précèdent le délai du processus Lean.
- La [CI](../.github/workflows/ci.yml) exécute les
  [contrôles publics](../crates/prooflab-cli/tests/obligation_e2e.rs) et conserve
  le dossier de qualification dans l'archive `pl3-lean`.

## Périmètre qualifié le 13 décembre 2026

La [révision de référence](https://github.com/Memorithm/ProofLab/commit/5b3578d474e12a53578d285a811fee6fbbd9290c)
a été rejouée sous Linux par [RemoteOps](https://github.com/Memorithm/RemoteOps/actions/runs/49139873813)
sur VM jetable. L'[archive de qualification 16689952726](https://github.com/Memorithm/RemoteOps/actions/runs/49139873813/artifacts/16689952726)
est privée. Son SHA-256 publié par GitHub est
`bcb48a62da45c950bc8641088bcc387f13db728173284af3c687fd02ee60bace`.
Le [journal public de la CI](https://github.com/Memorithm/ProofLab/actions/runs/49139643574/job/151161336746)
permet de comparer les verdicts suivants.

| Tentatives | Résultat |
|---|---|
| Première vérification et rejeu après suppression du dossier soumis | Deux acceptations, reçus distincts et liés |
| Mauvaise empreinte du reçu ou preuve enregistrée altérée | `integrity_error` |
| Preuve invalide | `rejected` |
| `sorry` ou recours à `propext` | `forbidden_axiom` |
| Dépassement du délai | `timeout` |
| Révision divergente | `environment_drift` |
| Délégation absente | `isolation_unavailable` |
| Nom de déclaration différent | `declaration_mismatch` |
| Fichier modifié | `source_mismatch` |

L'exécution valide le profil décrit ici pour un projet de confiance et une
déclaration préparée. Elle ne qualifie ni des projets Lake arbitraires, ni
l'import d'un producteur externe, ni la recherche autonome de démonstrations.

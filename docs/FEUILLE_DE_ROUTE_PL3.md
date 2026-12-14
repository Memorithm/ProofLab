# ProofLab — Feuille de route de développement PL-3

**13 décembre 2026 · Plan de travail · [Révision de départ `b49e2e5`](https://github.com/Memorithm/ProofLab/commit/b49e2e51397a33370c3c35fa16897eebf2929559)**

PL-3 désigne une série de travaux. La [version logicielle de départ](../Cargo.toml) est 0.1.0. Les cases ci-dessous correspondent à des travaux à valider.

**Objectif.** Permettre à un développeur de soumettre un énoncé inédit pour le banc, de chercher un contre-exemple et de faire vérifier une preuve Lean. Un second opérateur doit pouvoir retrouver les hypothèses, les sources et le verdict à partir du dossier enregistré.

**Premier cas d'usage.** Sur l'Algèbre de Friction, d'Écho et de Phase (FEP), produire une preuve de la loi de sélection au module 4 et un contre-exemple à l'associativité. Conserver les deux résultats et les rejouer dans un environnement neuf. Ce premier essai utilise une formalisation relue par un humain.

## Quand ouvrir ProofLab aux développeurs ?

| Décision | Conditions cumulatives | Usage ouvert |
|---|---|---|
| A · Développement interne | PL-3.0 et PL-3.1 validés | Soumettre une obligation formelle préparée, vérifier sous isolation, conserver et rejouer le verdict. |
| B · Pilote FEP | A, noyau de réfutation PL-3.3 et premier cas PL-3.5 validés | Traiter un cas externe de bout en bout avec revue humaine. Le banc reste consultatif pour le projet partenaire. |
| C · Recherche comparative | B, PL-3.2 et PL-3.4 validés | Comparer des stratégies de recherche à budget égal sur des familles déclarées. |
| D · Extension scientifique | C, puis qualification séparée de PL-3.5 pour les graphes, de PL-3.6 et de PL-3.7 | Étendre uniquement les usages qui ont passé leurs propres contrôles. |

Le corpus étendu peut avancer en parallèle du pilote. Le premier essai FEP ne dépend pas de la réussite d'un moteur de recherche autonome. Aucun de ces jalons ne rend automatiquement ProofLab obligatoire dans la CI d'un autre projet.

## Point de départ vérifié

| Domaine | État au 13 décembre 2026 | Écart à combler |
|---|---|---|
| [CI intégrée du 13 octobre](https://github.com/Memorithm/ProofLab/actions/runs/38444203775) | 281 tests du workspace réussis. Sept tests spécialisés ignorés par défaut, dont cinq exécutés séparément avec succès. | Dans ce run, [le corpus](../crates/prooflab-lean/tests/corpus_e2e.rs) et [la minimisation](../crates/prooflab-lean/tests/minimize_e2e.rs) n'ont pas été rejoués de bout en bout. |
| [Ligne de commande](../crates/prooflab-cli/src/lib.rs) | `promote` reçoit une proposition et `formalize` lie un énoncé formel déjà fourni à une conjecture. | Le [manifeste](../crates/prooflab-cli/Cargo.toml) déclare deux exécutables sans choix par défaut. Les exemples courts du guide sont ambigus. Il manque le parcours direct d'une nouvelle obligation vers une preuve conservée. |
| [Vérification](../crates/prooflab-lean/src/lib.rs) et [stockage](../crates/prooflab-fs-store/src/lib.rs) | API Rust pour Lean, contrôle des axiomes, vérification isolée et stockage persistant. | Relier ces capacités dans une commande reproductible et tester les échecs entre les étapes. |
| [Corpus](../crates/prooflab-lean/src/corpus.rs), [réfutation](../crates/prooflab-lean/src/false_conjectures.rs), [minimisation](../crates/prooflab-lean/src/minimize.rs) | Cinq cas de vérification dont un rejet attendu, cinq conjectures fausses contrôlées et deux cas de minimisation. | Mesurer séparément la vérification d'une preuve fournie et la découverte d'une preuve ou d'un témoin caché. |
| [Import authentifié](https://github.com/Memorithm/ProofLab/actions/runs/38444203891) | Import réussi d'une exécution Riemann archivée. Verdict `Observed`, qualification `not_evaluated`. | Les [producteurs déclarés](../crates/prooflab-core/src/bench_export.rs) sont Riemann et TDI. Chaque nouvelle source doit être qualifiée. Le transport direct TDI reste à établir. |

## Règles de décision scientifique

Ces règles s'appliquent à chaque étape et prolongent le [contrat scientifique du dépôt](../AGENTS.md).

- **Observation.** Un résultat numérique, une énumération, une signature ou un accord entre programmes alimente le dossier empirique. Son import ne peut produire `PROVED`.
- **Formalisation.** Enregistrer l'énoncé d'origine, ses hypothèses, les définitions et la traduction Lean. Faire relire leur correspondance. Lean vérifie ce qui a été formalisé.
- **Réfutation.** Un témoin vérifié doit satisfaire les hypothèses et contredire la conclusion. Le rattacher à l'énoncé exact, enregistrer `FALSIFIED` et bloquer la recherche de preuve de cette version.
- **Preuve.** Réserver `PROVED` à un artefact associé à la déclaration visée, accepté par le noyau Lean configuré et conforme à la politique d'axiomes. Refuser `sorryAx` et toute autorisation implicite.
- **Résultat indécis.** Distinguer une tentative rejetée, un dépassement de délai, un incident technique et une recherche sans témoin. Aucun de ces événements ne tranche la vérité de l'énoncé. En cas de preuve et de réfutation apparemment incompatibles, suspendre la publication et comparer les identités et hypothèses.

## PL-3.0 — Réparer le parcours local et la CI

**Responsables techniques** · `prooflab-cli`, `prooflab-lean` et [workflow CI](../.github/workflows/ci.yml). Départ immédiat.

- [x] **Lot 1.** Déclarer `prooflab` comme exécutable par défaut, conserver l'accès explicite à `prooflab-ingest-execution` et tester les exemples du [guide CLI](../crates/prooflab-cli/README.md).
- [x] **Lot 2.** Ajouter `corpus_e2e` et `minimize_e2e` au travail Lean. Vérifier que chacun lance effectivement des tests et que les rejets attendus ne créent aucun artefact de preuve.
- [x] **Lot 3.** Documenter un parcours depuis un dépôt propre. Signaler les versions, les capacités d'isolation et toute dépendance absente avant la première tentative.

**Validation.** Les cinq faux énoncés du contrôle sont réfutés. Les sept tests spécialisés de la base s'exécutent. Les deux exécutables répondent à `--help`. Les vérifications ordinaires, le contrôle du noyau à neuf et l'import authentifié restent verts sur la révision testée puis sur la révision intégrée.

**Validation PL-3.0 du 13 décembre 2026.** [PR #86](https://github.com/Memorithm/ProofLab/pull/86), [révision intégrée `8d9adab80f8e`](https://github.com/Memorithm/ProofLab/commit/8d9adab80f8ec008ff284ecefdfe10cd87634b83), [CI Rust et Lean](https://github.com/Memorithm/ProofLab/actions/runs/49134511412) et [import authentifié](https://github.com/Memorithm/ProofLab/actions/runs/49134511347). Les 285 tests ordinaires, les sept tests spécialisés de la base et le test Lean du guide ont réussi. Les cinq réfutations bloquent la recherche de preuve. Le corpus contient quatre acceptations et un rejet sans preuve. La minimisation vérifie les deux originaux, accepte un retrait et en rejette un sans preuve. L'import reste au statut `Observed`. La décision A dépend encore de PL-3.1.

Archives de cette révision · [pl3-lean 16684831925](https://github.com/Memorithm/ProofLab/actions/runs/49134511412/artifacts/16684831925) · [pl3-rust 16684378856](https://github.com/Memorithm/ProofLab/actions/runs/49134511412/artifacts/16684378856) · [bench-execution 16685140476](https://github.com/Memorithm/ProofLab/actions/runs/49134511347/artifacts/16685140476). Les empreintes SHA-256 figurent dans la PR. Le [guide de démarrage](PL3_DEMARRAGE.md) détaille les prérequis, les commandes et les limites de l’isolation.

Commandes de diagnostic dans un dépôt préparé. Exécuter les deux dernières après la construction Lean. L’option `--bin` désigne explicitement l’importateur.

```bash
cargo +1.98.1 run --locked -p prooflab-cli -- falsify
cargo +1.98.1 run --locked -p prooflab-cli --bin prooflab-ingest-execution -- --help
lake build
lake env leanchecker --fresh ProofLab
export PROOFLAB_TEST_REVISION="$(git rev-parse HEAD)"
cargo +1.98.1 test --locked -p prooflab-lean --test corpus_e2e -- --ignored --nocapture
cargo +1.98.1 test --locked -p prooflab-lean --test minimize_e2e -- --ignored --nocapture
```

Ces commandes ciblent les contrôles du dépôt. Les sources générées ou externes suivent le parcours isolé de PL-3.1.

## PL-3.1 — Vérifier, enregistrer et rejouer une obligation

Première implémentation pour [une déclaration préparée et son rejeu isolé](PL31_OBLIGATIONS.md).
**Décision A du 13 décembre 2026 · Usage interne pour une obligation préparée.** La révision ProofLab [`5b3578d474e1`](https://github.com/Memorithm/ProofLab/commit/5b3578d474e12a53578d285a811fee6fbbd9290c) a passé la CI publique et la [qualification Linux RemoteOps](https://github.com/Memorithm/RemoteOps/actions/runs/49139873813) sur VM éphémère. Le [workflow intégré](https://github.com/Memorithm/RemoteOps/pull/2380) vérifie séparément les douze verdicts, la filiation des reçus et les budgets. Les références RemoteOps sont réservées aux membres habilités. Le [guide](PL31_OBLIGATIONS.md) précise les limites de ce profil. La décision B reste ouverte.

Le 13 décembre 2026, [la PR #88](https://github.com/Memorithm/ProofLab/pull/88) a été intégrée en [`5b3578d474e1`](https://github.com/Memorithm/ProofLab/commit/5b3578d474e12a53578d285a811fee6fbbd9290c).
La [CI intégrée](https://github.com/Memorithm/ProofLab/actions/runs/49139643574) a exécuté 288 tests ordinaires et neuf spécialisés. Les [douze tentatives](../crates/prooflab-cli/tests/obligation_e2e.rs) comprennent deux acceptations et dix refus sans preuve supplémentaire. Le profil couvre une déclaration préparée, les empreintes des imports directs et les reçus disponibles. Un échec avant le noyau ne possède pas de reçu noyau. L'[import authentifié](https://github.com/Memorithm/ProofLab/actions/runs/49139643649) conserve le statut `Observed`.

Archives de cette révision · [pl3-lean 16687023321](https://github.com/Memorithm/ProofLab/actions/runs/49139643574/artifacts/16687023321) · [pl3-rust 16687400689](https://github.com/Memorithm/ProofLab/actions/runs/49139643574/artifacts/16687400689) · [bench-execution 16686239609](https://github.com/Memorithm/ProofLab/actions/runs/49139643649/artifacts/16686239609). Les empreintes SHA-256 figurent dans la PR.

**Dépendance** · PL-3.0. **Responsables** · CLI, noyau Rust, adaptateur Lean, stockage et RemoteOps pour l'exécution distante.

- [x] Exposer une commande de vérification d'une `ProofObligation` avec sa déclaration, son fichier Lean, son contrat d'invocation et son environnement observé. Réutiliser `verify_untrusted_obligation_with_lock` pour les sources générées ou tierces.
- [x] Enregistrer la révision, les empreintes des sources et des imports, les hypothèses, les axiomes autorisés et constatés, les budgets, le reçu du noyau et les diagnostics. Conserver les tentatives infructueuses séparément des preuves.
- [x] Repartir d'un stockage fermé puis rouvert. Contrôler l'intégrité, relancer le noyau dans l'environnement verrouillé et comparer l'énoncé, la politique et le verdict. Conserver l'identité de chaque exécution.
- [x] Qualifier sur Linux via RemoteOps une exécution bornée en temps, mémoire, CPU, processus et volume de sortie. Si un contrôle requis manque, arrêter la tentative et conserver la raison. Ne jamais basculer silencieusement vers une exécution moins isolée.

**Validation A.** Une preuve valide survit à la réouverture et au rejeu. Une preuve invalide, une déclaration différente, un axiome interdit, un fichier altéré, un environnement divergent, une isolation absente et un délai expiré ne produisent aucune nouvelle preuve. Le rapport permet de distinguer chacun de ces cas.

## PL-3.2 — Construire un corpus mesurable

L’[inventaire initial des contrôles publics](../experiments/PL-3.2/README.md) distingue dix exécutions de référence, neuf énoncés et sept groupes de répartition sur les naturels. Ces exemples exposent leurs solutions et sont exclus d’une évaluation à l’aveugle.

La [série publique de 40 énoncés](../experiments/PL-3.2/README.md) couvre cinq familles. Chaque famille fournit quatre preuves et quatre témoins. Le [rejeu](../crates/prooflab-cli/tests/public_corpus.rs) contrôle séparément les preuves des propositions vraies et les preuves des négations. La série reste hors des mesures de découverte. La cible de 100 + 100 et le protocole de séparation des jeux restent ouverts.

**Dépendance** · Inventaire dès PL-3.0, qualification après A. **Responsables** · corpus Lean et protocoles d'expérience.

- [x] **Premier palier public.** Vérifier 20 théorèmes connus et rejouer les témoins de 20 conjectures fausses. La [PR #93](https://github.com/Memorithm/ProofLab/pull/93), intégrée en [`395d152c31be`](https://github.com/Memorithm/ProofLab/commit/395d152c31be81590f4419c1ee1a32ef298ef07b), fournit les contrôles. L'[audit du candidat](https://github.com/Memorithm/ProofLab/actions/runs/49162376320/job/151234031632) compte quatre preuves, quatre réfutations et zéro cas indécis par famille. Les dix exécutions historiques sont exclues. L'[import intégré](https://github.com/Memorithm/ProofLab/actions/runs/49163154473) a réussi. Le premier [contrôle sur main](https://github.com/Memorithm/ProofLab/actions/runs/49163154438) a été interrompu par la fusion suivante. Le [contrôle commun aux deux séries](https://github.com/Memorithm/ProofLab/actions/runs/49163536243) reprend la série complète. Les références d'archives sont suivies dans la PR.
- [ ] **Deuxième palier.** Étendre la couverture à 100 théorèmes connus et 100 conjectures fausses. Répartir les cas entre arithmétique, logique, structures finies, algèbre et graphes.
- [ ] Versionner chaque énoncé avec ses sources, sa famille, ses hypothèses et une preuve ou un témoin de référence. Regrouper les variantes d'une même proposition avant de répartir les familles pour éviter les fuites.
- [ ] Séparer les contrôles publics de CI, le développement et l'évaluation réservée. Figer les règles de sélection et les empreintes avant la campagne. Garder les solutions de référence hors des entrées du chercheur.

**Validation.** Toutes les preuves de référence sont acceptées et tous les témoins de référence se rejouent. Publier les dénominateurs par famille, les doublons exclus et les cas indécis. Le taux de découverte à partir des seuls énoncés fait l'objet d'une mesure distincte.

## PL-3.3 — Chercher des contre-exemples avant les preuves

Premier [contrôle autonome d'associativité sur table finie](PL33_ASSOCIATIVITE.md). Le branchement automatique sur une obligation Lean reste à réaliser.

**Validation du noyau le 13 décembre 2026.** [PR #89](https://github.com/Memorithm/ProofLab/pull/89), [révision intégrée `0af8c21a56f8`](https://github.com/Memorithm/ProofLab/commit/0af8c21a56f8b730790645444d9417a8e623813d), [CI](https://github.com/Memorithm/ProofLab/actions/runs/49141056065) et [import](https://github.com/Memorithm/ProofLab/actions/runs/49141056075). Les 293 tests ordinaires et les neuf tests spécialisés ont réussi. Le [rapport FEP](../experiments/PL-3.3/fep-associativity.json) donne (0, 1, 2) au septième essai, avec 2 et 0 pour les deux parenthésages. Le contrôle distinct (3, 0, 1) donne 1 et 3. Le [test](../crates/prooflab-core/tests/finite_associativity.rs) vérifie le blocage de la recherche, les mutations, les bornes et les 16 tables sur deux éléments aux budgets de 0 à 9.

Archives de cette révision · [pl3-rust 16688100036](https://github.com/Memorithm/ProofLab/actions/runs/49141056065/artifacts/16688100036) · [pl3-lean 16687706847](https://github.com/Memorithm/ProofLab/actions/runs/49141056065/artifacts/16687706847) · [bench-execution 16687308913](https://github.com/Memorithm/ProofLab/actions/runs/49141056075/artifacts/16687308913). Les empreintes SHA-256 figurent dans la PR.

**Dépendance** · A pour le parcours intégré. **Responsable** · `prooflab-core`.

- [x] Étendre [la réfutation existante](../crates/prooflab-core/src/falsify.rs) au-delà des contrôles sur les naturels. Commencer par les tables d'opérations finies, les cas limites et l'énumération déterministe bornée.
- [x] Séparer la génération du témoin de sa vérification. Produire un exemple lisible et un enregistrement rejouable, avec le domaine, les bornes, la graine éventuelle et l'identité de la proposition.
- [x] Refuser un témoin modifié ou hors hypothèses. Préserver la distinction entre domaine fini entièrement parcouru et recherche interrompue.

**Validation.** Le vérificateur indépendant accepte le témoin FEP du premier pilote et rejette une version corrompue. Un test confirme que la réfutation bloque la recherche de preuve. Une recherche interrompue reste indécise.

## PL-3.4 — Automatiser une recherche de preuve bornée

**Dépendances** · A et PL-3.3. Le corpus PL-3.2 sert à la comparaison.

Premier [contrôle de recherche bornée sur les naturels](PL34_RECHERCHE.md). Le [protocole public](../experiments/PL-3.4/README.md) fixe deux ordres, quatre énoncés, les critères et les budgets. Une [troisième stratégie](../experiments/PL-3.4/STRUCTURAL.md) oriente les lemmes selon les opérations et ajoute un rejeu du double à budget inchangé. Un [contrôle de composition](../experiments/PL-3.4/COMPOSITION.md) traite la reprise entre rejets enregistrés. Le [contrôle de ressources](../experiments/PL-3.4/RESOURCES.md) relève temps CPU et pic mémoire par essai isolé. Un [contrôle SIGKILL](../experiments/PL-3.4/INTERRUPTION.md) couvre une interruption du superviseur sur le même hôte. Le [banc DEV12](../experiments/PL-3.4/DEV12.md) compare les quatre ordres sur douze autres questions publiques de développement. Après DEV12, le [contrôle de chaînes](../experiments/PL-3.4/CHAIN.md) traite la sélection directe et les chemins de quatre lemmes au plus. Un [contrôle apparié](../experiments/PL-3.4/DYNAMIC.md) compare le graphe fixe à celui construit depuis l'énoncé. L’évaluation réservée et la décision C restent ouvertes.

- [ ] Construire d'abord une référence déterministe avec un ordre fixé de tactiques Lean. Comparer ensuite les stratégies candidates avec les mêmes énoncés, imports et budgets. Les générateurs proposent des scripts, le noyau statue.
- [ ] Évaluer à part la production de conjectures et leur traduction en Lean. Sur un jeu d'observations de développement, tracer chaque proposition jusqu'à sa source. Mesurer combien de traductions préservent les hypothèses et la conclusion après relecture. Écarter toute traduction non conforme avant la recherche de preuve.
- [ ] Enregistrer chaque essai, son lien au candidat, son coût et son issue. Une reprise doit retrouver exactement la file de travail, les versions et les budgets restants. Vérifier l'état réel après une interruption avant toute relance.
- [ ] Préenregistrer les critères et les plafonds par problème. Mesurer les preuves acceptées, réfutations vérifiées, abstentions, rejets, délais et incidents, avec temps CPU, mémoire maximale et nombre d'essais.

**Validation C avec B et PL-3.2.** À partir d'un énoncé de contrôle sans sa preuve, obtenir au moins un script accepté puis le rejouer à neuf. Produire un rapport comparatif incluant les échecs. Une stratégie sans avantage mesuré conserve son statut expérimental.

### GPU01 · Sondes parallèles hors noyau

Le [banc Rust et WGSL](../experiments/PL-3.4/gpu/README.md) évalue les
égalités Nat par lots. La CI logicielle sert à la parité, le passage physique
relève de RemoteOps. Les candidats sont contrôlés par Rust. Aucune décision
de preuve n'est déléguée au GPU.

## PL-3.5 — Qualifier FEP sur deux problèmes distincts

**Dépendances** · A et le premier moteur PL-3.3. Le volet graphes vient après le pilote.

### Pilote de développement

Le [parcours import, réfutation, preuve et rejeu](PL35_FEP.md) traite les trois propositions séparément. La revue humaine de la formalisation et le rejeu par un second opérateur restent à consigner pour la décision B.

- [x] Ajouter un adaptateur FEP distinct des producteurs existants. Importer une observation publique avec sa révision, le protocole et les octets vérifiés. Refuser une substitution de producteur ou de contenu. Conserver le statut d'observation à l'import.
- [x] Définir directement en Lean la [loi de phase au module 4](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/docs/source/FEP_niveau1_separation_exacte_K4.md) à partir du déplacement cyclique. Prouver séparément que le résultat est le premier opérande à parités égales et le second sinon.
- [x] Soumettre la conjecture d'associativité sans fournir le témoin au chercheur. Conserver comme contrôle indépendant le triplet `(3, 0, 1)`. Les deux parenthésages donnent respectivement 1 et 3. Tout autre témoin vérifié convient.

**État technique du 13 décembre 2026.** La [PR #91](https://github.com/Memorithm/ProofLab/pull/91), intégrée en [`1c2e621efe9d`](https://github.com/Memorithm/ProofLab/commit/1c2e621efe9d22acadd673e913428b00e297d6f7), a passé la [CI](https://github.com/Memorithm/ProofLab/actions/runs/49153078680) et l'[import authentifié](https://github.com/Memorithm/ProofLab/actions/runs/49153078629). Le [job Lean](https://github.com/Memorithm/ProofLab/actions/runs/49153078680/job/151204204552) a accepté les deux lemmes sans axiomes et produit un reçu. Le [rejeu sur une VM neuve](https://github.com/Memorithm/ProofLab/actions/runs/49153078680/job/151205956767) a retrouvé l'observation, la réfutation et les deux preuves. Ces deux jobs relèvent de la même exécution automatique. La décision B reste ouverte.

Archives de cette révision · [pl3-lean 16693210350](https://github.com/Memorithm/ProofLab/actions/runs/49153078680/artifacts/16693210350) · [pl35-replay 16691659962](https://github.com/Memorithm/ProofLab/actions/runs/49153078680/artifacts/16691659962) · [pl3-rust 16692712428](https://github.com/Memorithm/ProofLab/actions/runs/49153078680/artifacts/16692712428) · [bench-execution 16693090338](https://github.com/Memorithm/ProofLab/actions/runs/49153078629/artifacts/16693090338).

**Validation B.** Un second opérateur retrouve la preuve Lean du lemme et la réfutation de l'associativité à partir des dossiers conservés. Une mutation de la table ou du triplet doit être détectée si elle invalide le résultat. Ce témoin public sert à la régression et reste exclu des mesures de découverte à l'aveugle.

### Extension aux graphes

Le [bilan des graphes FEP](PL35_GRAPHES.md) sépare les résultats Lean, le contrôleur Rust et les obligations ouvertes. Le [pilote intégré par la PR #91](https://github.com/Memorithm/ProofLab/pull/91) a passé le [rejeu automatisé](https://github.com/Memorithm/ProofLab/actions/runs/49153078680). La décision B reste ouverte.

- [x] Formaliser le [contre-exemple passif à quatre portes](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/research/reconstruction/graphes/README.md) et établir la différence de câblage malgré l'égalité des observations.
- [ ] Pour la reconstruction active, expliciter les accès aux sorties, les ports ordonnés contigus, le marquage, la remise à zéro et la fiabilité des lectures. Prouver successivement la distinction des représentants, la terminaison puis l'isomorphisme sur la partie accessible.

**Validation.** Rapporter séparément les lemmes acceptés et les obligations encore ouvertes. Le [certificat expérimental FEP](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/results/reconstruction/graph_probe.json) reste une référence de régression. Sa reproduction ne suffit pas à valider le théorème général.

## PL-3.6 — Qualifier les circuits booléens à calculs partagés

**Dépendances** · B pour l'adaptateur, C pour une campagne comparative. **Responsabilité** · le projet producteur fournit les données autorisées, ProofLab définit les propositions et vérifie les certificats.

- [ ] Démarrer avec des circuits synthétiques publics ET, OU et XOR. Fixer la grammaire, les entrées, la taille et la notion d'équivalence avant la mesure.
- [ ] Traiter séparément l'équivalence fonctionnelle, la minimalité dans une classe bornée et l'identification du câblage d'origine. Enregistrer pour chaque essai les observations et interventions permises.
- [ ] Exiger un témoin de désaccord pour deux fonctions distinctes. Si deux graphes différents reproduisent toutes les observations autorisées, restituer l'ambiguïté au lieu de choisir arbitrairement un original.

**Validation.** Pour deux circuits équivalents de topologies différentes, le banc confirme l'équivalence et signale l'ambiguïté du câblage en observation passive. Sur une seconde paire non équivalente, il fournit une entrée qui sépare les sorties. Il refuse une affirmation de minimalité sans justification vérifiable de la borne inférieure. Les données privées restent chez le producteur.

## PL-3.7 — Minimiser les hypothèses et tester les généralisations

**Dépendances** · A pour les contrôles existants, C pour l'extension automatique.

- [ ] Retirer une hypothèse à la fois et vérifier à nouveau l'énoncé. Enregistrer un nouveau résultat avec ses dépendances. L'échec d'une tentative de preuve ne démontre pas la nécessité d'une hypothèse.
- [ ] Créer une proposition distincte pour chaque généralisation avec un lien vers sa proposition mère. Repasser par la réfutation et la vérification formelle.
- [ ] Exercer au moins un retrait accepté, un retrait dont un contre-exemple établit l'impossibilité et une généralisation encore indécise.

**Validation.** Les trois parcours conservent le théorème initial et permettent de reconstruire la filiation des résultats. Aucune généralisation n'hérite automatiquement du verdict de son parent.

## Suivi et responsabilités

Chaque PR cite un jalon, le périmètre, la révision, les commandes, les résultats positifs et négatifs et les limites. Après fusion, rattacher le lien de CI intégré et les identifiants des artefacts au jalon. Cocher uniquement ce que les éléments conservés permettent de rejouer.

- **ProofLab** possède les énoncés, les hypothèses et les décisions mathématiques. Le développement du moteur se fait en Rust et les preuves en Lean.
- **SciRust et SciRust-Verify** restent les références pour les composants scientifiques réutilisables et l'authentification des dossiers. Consulter [la politique de réutilisation](../AGENTS.md) avant de créer une nouvelle brique.
- **SciRust Hub, RemoteOps et ElasticXxx** conservent respectivement l'identité des tâches et leur admission, l'exécution distante et l'application des limites, puis la politique de ressources. Les secrets et les données de campagnes privées restent hors du dépôt public.

Les références de départ sont [Lean 4.33.1](../lean-toolchain), [mathlib verrouillée](../lakefile.lean), Rust 1.98.1 dans la [CI](../.github/workflows/ci.yml) et le [contrat d'import](BENCH_EXECUTION_INGEST.md). Tout changement de version doit disposer de son propre résultat de qualification. Le [plan d'exécution isolée du 27 septembre, complété le 13 octobre](https://github.com/Memorithm/ProofLab/blob/46b81e82d517351b91117b5709612de1d906037f/.agent/PROOFLAB_ECOSYSTEM_ROADMAP.yaml) complète cette feuille de route.

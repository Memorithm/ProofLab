# PL-3.5 · Peut-on identifier le câblage d’un circuit FEP ?

Source du modèle et du témoin A/B · Memorithm, [FEP, 13 décembre 2026, sections 1 à 3](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/research/reconstruction/graphes/README.md).
La [loi de phase](../ProofLab/FEP/Phase.lean) est celle du [pilote](PL35_FEP.md).

## Pourquoi la réponse passive ne suffit pas

Les entrées nommées sont numérotées de 0 à 3. Les portes u, v, w et la sortie
occupent les fils 4 à 7. Le type de chaque ligne interdit les références aux
portes suivantes. Les deux voies indépendantes calculent ET et la phase modulo 4.

| Porte | A | B |
|---|---|---|
| u | a, c | a, c |
| v | b, c | d, u |
| w | u, v | b, u |
| sortie | d, w | v, w |

[Passive.lean](../ProofLab/FEP/Passive.lean) utilise ces mêmes lignes pour
l’évaluation et le test des arêtes. Dans B, u alimente v et w. Dans A, chaque
porte alimente au plus une autre porte. Même en ignorant l’ordre des ports,
aucune injection des portes de B dans A ne préserve ces arêtes (`noRenaming`).

Les sorties coïncident pour tous les choix des bits et phases (`passive`).
La loi `collapse` réduit les deux phases à celle de d combiné avec u.
Le résultat `adaptive` couvre tout nombre fini de requêtes déterministes
choisies selon l’historique des réponses.

## Ce que change le marquage

[Active.lean](../ProofLab/FEP/Active.lean) suppose un réseau statique avec
sorties ordonnées connues, éventuellement confondues. Les ports de chaque
sommet forment une liste finie, ordonnée, sans trou. Une route commence à
une sortie et consomme un port à chaque pas, même sur une boucle.

Chaque essai remet tous les registres à zéro. Seul le terminus d’une écriture
valide reçoit la phase 3. Une lecture valide combine le registre avec la phase 1.
Le dispositif distingue de façon fiable une route invalide (0), un terminus
non marqué (1) et un terminus marqué (3). Une panne de lecture ne vaut jamais 0.
Le théorème `replies` couvre un nombre fini quelconque d’écritures.

L’expérience `separate` part de l’unique sortie. Écrire par les ports 0 puis 1
échoue silencieusement dans A car d est une feuille. Dans B, l’impulsion atteint u.
La lecture par 1 puis 1 arrive sur v dans A et sur u dans B. Elle donne 1 dans A
et 3 dans B. Le dispositif actif ajoute le routage, la mémoire et la remise à zéro.

## Portée des preuves

| Résultat Lean | Conclusion sous les hypothèses du modèle |
|---|---|
| `same`, `different`, `decode` | La phase 3 identifie un même terminus valide pour deux routes. Deux terminus valides distincts donnent 1. |
| [`scanPorts`, `terminates`](../ProofLab/FEP/Discovery.lean) | Pour tout réseau fini et toute file initiale finie, il existe une exécution finie de la découverte avec représentants distincts. Chaque nouveau sommet réduit le nombre de sommets restant à découvrir. Sinon la file raccourcit. |
| `identifiable` | L’accord sur toutes les expériences à une écriture implique une bijection sur les sommets accessibles, préservant les sorties et chaque position de port. |
| [`certified`](../ProofLab/FEP/Certificate.lean) | Un candidat fini satisfaisant le certificat est isomorphe à la partie accessible. Les vérifications portent sur ses représentants, les sorties, chaque port annoncé et le premier port manquant. La contiguïté exclut tout port ultérieur. |

Les deux derniers résultats expriment la bijection par une relation totale
sur les deux parties accessibles, fonctionnelle dans les deux sens.
Aucune observation ne garantit la récupération de composants inaccessibles.

**Obligations ouvertes.** Relier formellement toute exécution de découverte
à la production d’un certificat valide. Vérifier la correspondance avec le
code Rust et la variante FEP qui regroupe les écritures par bits. La preuve
de terminaison concerne la relation de découverte Lean. Le budget opérationnel
peut interrompre une exécution Rust avant la fin. La fidélité du matériel est
une hypothèse. La revue humaine du pilote reste distincte.

## Rejeu et régressions

Dans un dépôt préparé selon le [guide](PL3_DEMARRAGE.md), exécuter dans l’ordre

```bash
lake build
bash scripts/check-fep-graphs.sh
lake env leanchecker --fresh ProofLab
cargo +1.98.1 test --locked -p prooflab-core --lib fep::graphs::tests::
```

Le [contrôle CI](../scripts/check-fep-graphs.sh) exige une liste d’axiomes
vide pour chaque résultat audité. Le journal `fep-graphs.log` est conservé
dans l’archive Lean. Le rejeu du pilote sur une seconde machine porte sur
les deux propositions de parité du pilote.

[Le contrôleur Rust](../crates/prooflab-core/src/fep/graphs.rs) compare les
représentants un à un. Il construit un candidat puis relit le dispositif
avec un budget commun. Pour n sommets, m ports et r sorties, la vérification
seule demande r + n² + m + n lectures. Les comparaisons portent sur toutes les
paires ordonnées, diagonale comprise. Une lecture manquante, une phase inconnue,
une incohérence détectée ou un budget épuisé empêchent de rendre un certificat.

Le test exhaustif choisit indépendamment pour chaque sommet une liste de
0, 1 ou 2 ports parmi 1 + 3 + 9 possibilités, puis deux sorties parmi
3 × 3 couples. Il vérifie les 19 773 cas étiquetés, y compris les boucles et
sorties répétées, en comparant avec les identités cachées du simulateur.
Ce test interne est distinct du [certificat expérimental FEP de 196 745 cas](https://github.com/Memorithm/FEP/blob/8efbc645ee68f966b5ee664ec201dcb4c2278b07/results/reconstruction/graph_probe.json).
Aucun test Rust ne confère un statut de preuve.

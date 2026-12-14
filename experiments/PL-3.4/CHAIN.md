# PL-3.4 · Sélection directe et chaînes bornées

Contrôle de développement postérieur à DEV12. Les quatre stratégies et la
matrice historique restent inchangées. Le cas 11 est une régression connue.
Aucun nouveau taux de découverte, aucune ouverture d'un jeu réservé.

Le nouvel ordre chain cherche un terme commun par réductions orientées dans
un graphe fini. Les seuls nœuds imbriqués ont la forme a op (b op c).
Proposer au plus quatre applications de lemmes par chaîne. Vérifier le sens
des arêtes et l'absence de détours sur une cible intermédiaire commune.
Le validateur doit refuser tout ajout de texte au script et tout script de
chaîne ne correspondant pas à la déclaration. Conserver la liste historique.

## Contrôles avant exécution

Huit sondes sur 0 à 7, un seul essai isolé de 30 secondes par contrôle,
un fil Lean, plafond de 8 Gio et quota de 200 000 µs par 100 000 µs.
Aucun import ni axiome admis. Exiger une preuve auditée pour chaque identité.

| Égalité | Applications attendues |
|---|---:|
| 1 * n = n | 1 |
| n = 1 * n | 1 |
| 0 * n = 0 | 1 |
| 1 * n = n + 0 | 2 |
| 0 + (1 * n) = n + 0 | 3 |
| 0 + (1 * n) = 1 * (0 + n) | 4 |
| 1 * (0 + n) = 0 + (1 * n) | 4 |
| 0 + (1 * n) = 1 * n | 1 |

Rejouer les cas 1 et 6 sur une VM neuve avec des reçus indépendants.
Sur 0 + (2 * n) = n + 0, exiger un témoin en 1 sans invocation de Lean.
Sur un débordement interne ou externe, arrêter sans preuve ni réfutation.
Conserver les diagnostics de tout écart. Ces exemples vérifient la construction
des scripts, pas la longueur minimale d'une preuve au sens du noyau.

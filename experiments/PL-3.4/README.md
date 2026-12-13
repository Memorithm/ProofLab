# PL-3.4 · Contrôle public de recherche sur les naturels

Protocole v1 du 13 décembre 2026. Le test porte sur le fonctionnement du banc.
Aucun jeu réservé, taux de découverte général ou avantage scientifique n'est en jeu.

Chaque question est une égalité universelle en une variable naturelle `n`.
Les deux membres utilisent les expressions `NatExpr` de ProofLab. La commande
ne reçoit ni preuve ni témoin. Aucune importation Lean explicite. La liste
d'axiomes autorisés est vide. Même version, mêmes limites et mêmes problèmes
pour les deux ordres suivants.

- `rfl-first` essaie `rfl`, `exact Nat.add_comm _ _`, `exact Nat.mul_comm _ _`.
- `comm-first` essaie les deux lemmes dans cet ordre, puis `rfl`.

Avant chaque recherche, essayer les huit valeurs de 0 à 7 en ordre croissant,
avec arrêt au premier témoin validé. Un dépassement arithmétique arrête le
traitement. Chaque problème dispose au plus de trois appels isolés de 30 s
de délai superviseur chacun, avec le profil PL-3.1 par appel. Le rejeu a son
propre appel et ne compte pas comme candidat. Arrêter au premier succès ou
incident. Seul un rejet ordinaire permet de passer au candidat suivant.

| Contrôle | Énoncé | Critère |
|---|---|---|
| addition | n + 3 = 3 + n | Obtenir puis rejouer un script accepté après au moins un rejet pour l'ordre de référence |
| réécriture définitionnelle | n + 0 = n | Conserver le premier succès et son coût |
| carré | n × n = n | Retrouver un témoin et bloquer toute tentative |
| double | n + n = 2 × n | Épuiser les candidats sans attribuer de verdict mathématique |

Compter les essais, les rejets, les acceptations, les réfutations, les
abstentions, les délais et les incidents. Conserver les temps muraux observés
séparément des identifiants de preuve. Le temps CPU cumulé et le pic mémoire
restent à instrumenter avant une campagne comparative. Les résultats
s'appliquent uniquement à ces quatre contrôles publics.

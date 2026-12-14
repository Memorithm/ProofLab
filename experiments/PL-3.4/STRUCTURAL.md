# PL-3.4 · Ordre guidé par les opérateurs

Protocole du 14 décembre 2026. Extension de développement après le résultat
public de la [PR #95](https://github.com/Memorithm/ProofLab/pull/95).
Le cas du double est déjà connu. Les mesures servent à la régression.

Reprendre les quatre [questions](questions.json), les deux ordres et
les [budgets initiaux](README.md) sans les modifier. Ajouter un troisième
ordre, `structural`, qui choisit ses candidats d'après les opérations de tête.

- Pour une somme face à un produit, essayer les lemmes du double avec
  le facteur 2 à gauche puis à droite, dans le sens de l'égalité, puis
  la réflexivité. La sélection ne lit ni le nom du cas ni ses coefficients.
- Pour deux sommes ou deux produits, commencer par la commutativité de
  leur opération, puis la réflexivité et l'autre commutativité.
- Autres formes, conserver la file de référence `rfl-first`.

Conserver la réfutation avant Lean, les trois appels au plus par ordre
et par problème, les 30 secondes par appel, zéro import explicite et zéro
axiome admis. Mesurer les tentatives et leur durée murale, avec les échecs.
Critères de régression pour la nouvelle stratégie sur les quatre problèmes
publics, dans l'ordre addition, définition, carré et double, respectivement
une preuve en un essai, une en un essai, une réfutation sans appel,
puis une preuve en un essai. Rejouer le double sur une VM neuve à partir
du reçu transmis séparément. Les deux références doivent conserver leurs
verdicts et leurs nombres d'essais.

Hors comparaison, contrôler les trois autres écritures du double, rejeter
le faux triplement avant Lean et vérifier la coupure à un essai sur un
cas qui nécessite le second lemme. Aucun résultat de cette série ne suffit
à conclure à un gain sur un corpus réservé.

**Erratum du 14 décembre 2026.** La [version initiale](https://github.com/Memorithm/ProofLab/blob/d3e0243773c0f82b9f2d487240085e172385347a/experiments/PL-3.4/STRUCTURAL.md)
prévoyait par erreur deux essais pour la définition. Son membre droit est
un atome. La règle de repli déjà fixée impose donc `rfl` en premier.
Le décompte attendu est corrigé à un essai à la suite de la revue de la PR
#96. Les questions, files, budgets et critères de preuve restent identiques.

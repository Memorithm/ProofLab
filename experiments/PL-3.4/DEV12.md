# PL-3.4 · DEV12, comparaison appariée de développement

Série publique élaborée après le gel des quatre stratégies à la révision
`4b1dace981553556ac578dfe0b4a8f1273911684`. La CI peut la rejouer. Ce jeu ne pourra jamais servir
d'évaluation réservée. Aucune conclusion de nouveauté ou de supériorité
générale. Les décisions B et C restent ouvertes.

## Sélection avant exécution

[Douze entrées ordonnées](dev12.json) de la grammaire Nat, empreinte SHA-256
`1f217a70a9c5436e38dc6b3fbcc615571ee8387085b747943665e24e9d3ba114`. Indexation à partir de 1. Quatre blocs de trois exemples
choisis pour exercer des comportements différents, dont un voisin faux
par bloc. Les blocs portent sur la commutativité (1–3), la réduction
définitionnelle (4–6), deux expressions réductibles au même terme (7–9)
et la multiplication à gauche (10–12). Les indices 3, 6, 9 et 12 ont pour
premiers témoins respectifs 0, 1, 0 et 1. Les huit autres identités sont
des cibles de recherche. Une cible non résolue reste indécise.

Aucune reprise textuelle à symétrie près des quatre entrées initiales ni
des contrôles auxiliaires du double et de la composition. Les familles et
lemmes peuvent se recouper. Le chercheur reçoit uniquement les deux arbres
de chaque question. Ni le corpus de 40 contrôles publics PL-3.2 ni une clé
de correction ni une preuve de référence ne sont ses entrées.

## Contrat et critères

- Exécuter les quatre ordres rfl-first, comm-first, structural, compose
  en rotation cyclique d'un cran à gauche par question, un processus et
  un magasin neufs par paire. Pas de relance sélective. Conserver les échecs.
- Huit sondes sur 0 à 7, trois essais au plus, 30 secondes par essai,
  un fil Lean, 8 Gio, quota CPU de 200 000 µs par 100 000 µs, mêmes versions,
  aucun import, liste d'axiomes vide. Rejouer sur VM neuve l'acceptation
  de la question 7 par compose si elle existe. Son absence reste un résultat.
- Indicateur principal par ordre : nombre de cibles acceptées sur huit.
  Distinguer les quatre réfutations attendues sans Lean. Compter séparément
  les budgets épuisés, les rejets, les délais et les incidents. Comparer les
  gains et pertes question par question contre rfl-first.
- Vérifier les reçus et enregistrer les tentatives, le temps CPU cumulé,
  le maximum des pics mémoire et le temps écoulé des essais. Un coût manquant
  rend la mesure incomplète. Aucun classement temporel sur un seul passage.
- Toute contradiction, matrice incomplète, dérive d'entrée, absence de reçu
  requis ou témoin inattendu invalide le contrôle. Aucun minimum de succès
  imposé à une stratégie. Aucune adaptation des stratégies à ce jeu.

# PL-3.4 · Graphe construit à la demande

Contrôle de développement public après la stratégie chain de la révision
`5e9d6629310c1969cc568eddbfbe9de9a7cd5614`. Questions choisies pour exercer explicitement
les nouvelles règles. Aucune conclusion de généralisation ou de vitesse.
La série DEV12, ses ordres et les décisions B et C restent inchangés.

## Entrées et limites

Douze lignes de [dynamic.jsonl](dynamic.jsonl), SHA-256
`5bfc50e37f9856d270447a42a5f8829f0d8575ac9f5d8b42d2ad29ddcdd78599`. Deux recherches par ligne, chain puis dynamic
sur les lignes impaires, ordre inverse sur les lignes paires. Processus et
magasins distincts. Même profil sans import ni axiome, huit sondes, deux
essais maximum de 30 secondes chacun, un fil Lean, plafond de 8 Gio et
quota de 200 000 µs par 100 000 µs. Recherche de chemin limitée à quatre
arêtes, 32 sommets et 64 arêtes pour le graphe dynamique.

## Critères

- Cas 1 à 8, réduction et commutation à la racine ou dans le sous-terme
  droit. Exiger une preuve de dynamic au premier essai. Rejouer sur VM
  neuve les cas 2 (congruence et commutation) et 5 (chemin entre deux
  expressions imbriquées) avec reçus indépendants.
- Cas 9, régression directe de l'élément neutre. Cas 10, permutation
  de trois termes, sans ajouter de règle d'associativité. Conserver les
  résultats, y compris les épuisements. Aucun seuil pour chain.
- Cas 11 et 12, exiger un témoin respectivement en 0 et 1, aucun appel
  Lean et budget intact pour les deux ordres.
- Rapporter les indices acceptés sur dix, les gains et pertes appariés,
  les refus, les appels et les coûts. Un épuisement reste indécis.
  Refuser les rapports incomplets, toute dérive de plan, tout incident,
  toute mesure absente sur un essai et tout reçu incohérent.

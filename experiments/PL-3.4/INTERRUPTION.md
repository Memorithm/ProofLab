# PL-3.4 · Arrêt brutal pendant une vérification

Contrôle Linux de développement. Même environnement Lean isolé, huit sondes,
30 secondes par essai et mêmes limites de ressources que RESOURCES.md.

- Sur la définition publique en ordre comm-first et trois essais, tuer
  le superviseur de recherche par SIGKILL pendant le deuxième groupe actif.
  Exiger un premier rejet inchangé, une interruption sans verdict Lean et
  une acceptation vérifiée par le troisième essai. Aucun quatrième lancement.
- Sur la même entrée avec un seul essai, interrompre le premier et exiger
  un incident terminal sans preuve, sans nouvel essai et sans budget.
- Refuser un second écrivain, un plan différent, une empreinte modifiée,
  un journal altéré, un enregistrement partiel et une seconde récupération.
- Les coûts de l'essai interrompu ne sont pas assimilés à zéro. Exclure
  ces expériences du tableau des 16 recherches de référence.

Une interruption n'est ni une réfutation ni un rejet Lean. Aucune conclusion
sur les coupures électriques, les pannes de disque ou la reprise multi-hôte.

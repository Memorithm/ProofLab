# PL-3.4 · Composition et reprise par étapes

Contrôle de développement public hors des douze recherches existantes.
Même environnement isolé, sans import ni axiome admis, huit sondes,
30 secondes maximum par essai et deux essais par recherche pour ce contrôle.

- Comparer sur `0 + n = 1 * n` une exécution continue et deux processus
  successifs. Attendre le rejet de `rfl`, puis une transitivité via `n`.
  Comparer scripts, verdicts et budget. Conserver le premier reçu et son coût.
- Refuser un changement de plan, de reçu ou de journal, et une seconde
  consommation du point de reprise. Aucun de ces refus ne doit lancer Lean.
- Rejouer le deuxième essai de la recherche reprise sur une VM neuve avec
  un reçu indépendant, en contrôlant la source et la liste vide d'axiomes.
- Pour `0 + n = 2 * n`, attendre un témoin en 1 sans invocation de Lean.

Tout écart invalide le contrôle. Aucun résultat de performance, de nouveauté
ou de généralisation hors de ces exemples ne sera déduit de cette expérience.

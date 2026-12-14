# PL-3.4 · GPU01, sondes Nat par lots

Profil de développement indépendant des mesures DEV12. Noyau WGSL en
entiers non signés, une égalité par invocation. Pour n de 0 à 7, rendre
le premier désaccord ou l'absence de désaccord borné. Renvoyer au CPU
toute constante ou opération hors du domaine u32 avant toute décision
affectée. Rust recalcule les résultats en u64 avec NatExpr::eval, y compris
les débordements. Aucune sortie du shader n'est une preuve ni un certificat.

## Validation fixée avant lancement

- Questions publiques dynamic.jsonl et chain.jsonl, cas limites et lots
  synthétiques déterministes de 4 096, 65 536 et 262 144 égalités.
  Inclure les deux opérations, les expressions imbriquées, les successeurs,
  les débordements et les témoins tardifs. Vérifier chaque ligne avec
  l'oracle CPU. Exiger zéro écart et refuser une sortie altérée.
- Qualifier le chemin logiciel Vulkan séparément. La cible matérielle est
  le GPU Apple du Mac mini via Metal sous RemoteOps, sans charge résidente.
  Refuser l'adaptateur CPU pour cette qualification. Aucun repli logiciel
  silencieux, aucun arrêt de service ou de compilation iOS.
- Un échauffement, puis cinq passages par taille. Médianes CPU séquentiel
  et aller-retour WGPU, avec envoi, exécution, synchronisation et lecture.
  Isoler préparation et compilation. Ces mesures n'incluent pas Lean et ne
  permettent pas de conclure à une accélération de la preuve. Publier les
  écarts, les replis et les temps même sans gain. Aucun seuil de vitesse.

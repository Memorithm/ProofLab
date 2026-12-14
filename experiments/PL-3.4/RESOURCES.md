# PL-3.4 · Coût des vérifications isolées

Contrôle de développement sur les douze recherches publiques existantes et
sur la composition avec reprise. Conserver les ordres, huit sondes, plafonds
de trois essais (deux pour la composition), 30 secondes par essai et politique
d'isolation existante (8 Gio, quota CPU de 200 000 µs par 100 000 µs).

Avant suppression de chaque cgroup v2 vide, relever usage_usec de cpu.stat
et memory.peak. Exiger en CI des entiers strictement positifs sur les
acceptations et rejets, identiques entre journal et rapport. Exiger zéro
appel sur les réfutations par sonde. Vérifier la préservation des coûts
historiques après reprise et la présence de nouvelles mesures au rejeu.

Additionner les temps CPU et prendre le maximum des pics par recherche.
Le cas sans appel a un total CPU nul et aucun pic mesuré. Les refus,
les compteurs manquants et les erreurs techniques ne valent jamais preuve.
Aucun seuil comparatif, classement de vitesse ou gain attendu.

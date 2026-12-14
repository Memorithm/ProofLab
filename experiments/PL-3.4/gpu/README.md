# GPU01 · Sondes Nat en lots

Ce banc de recherche Rust et WGSL est indépendant du binaire Lean et du
workspace de production. Il ne modifie ni les tentatives ni les reçus Lean.
Voir le [protocole](PROTOCOL.md). Le module réutilise directement les arbres
et l'évaluation u64 de prooflab-core. L'[adaptateur SciRust](https://github.com/Memorithm/scirust/blob/dca85566757b298f5dc6ddfa1dcc39e516ae70c6/scirust-gpu/src/wgpu_compute_adapter.rs)
a été examiné. Pour ce test, le choix explicite entre un adaptateur CPU Vulkan
et un appareil Metal intégré est contrôlé avant toute allocation sur le GPU.
Le programme n'utilise ni FLOPs ni calcul approché pour comparer les entiers.

## Reproduction

Dans ce répertoire avec Rust 1.89.0 et le verrou fourni, exécuter sur un
poste Linux doté de Vulkan logiciel pour valider l'algorithme.

```bash
cargo +1.89.0 test --locked
cargo +1.89.0 run --locked -- --software ../dynamic.jsonl
```

Le passage physique via RemoteOps utilise le même verrou, un build release et
`--metal` sur Apple M4 intégré. Le mode Metal refuse le backend CPU.
Sans fichier, le binaire traite les contrôles et les trois tailles synthétiques.
Avec un fichier JSONL, chaque ligne contient exactement `left` et `right`
au format de [dynamic.jsonl](../dynamic.jsonl). Les limites sont 32 Mio et
262 144 questions non vides. Les données compilées sont publiques.

## Interprétation

Une invocation par égalité, groupes de 64. Chaque expression occupe quatre
mots u32, trois opérandes et des marqueurs de variables, opérations et
dépassement. Un calcul non représentable renvoie 9 pour réévaluation CPU.
Les codes finaux `cpu_checked_codes` de 0 à 7 indiquent la première différence,
8 signifie aucune différence sur ces huit valeurs et 10 un dépassement u64.
Tous sont vérifiés par Rust. Pour produire une réfutation enregistrée,
réutiliser la question avec `prooflab search-nat`. Ce banc ne promeut rien.

- `pack_ns`, `buffers_ns` et `init_ns` sont mesurés séparément.
- Les séries triées contiennent cinq mesures après échauffement. L'indice 2
  est la médiane. `cpu_ns` mesure la boucle Rust séquentielle u64.
- `roundtrip_ns` va de l'envoi des arbres compactés à la lecture des réponses,
  y compris la remise à blanc, l'encodage des commandes et la synchronisation.
  Ce n'est pas le temps du shader seul.
- `checked_ns` inclut en plus la comparaison au tableau u32 préétabli et les
  replis u64. Le calcul préalable des références, la vérification finale
  intégrale et la lecture du fichier restent hors de cette durée. Aucune
  de ces valeurs ne mesure un débit de preuve ou le temps complet du programme.

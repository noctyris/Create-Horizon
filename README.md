# Create pour Horizon — réécriture propre

Portage en Rust du mod **Create 6.0.10** (Minecraft 1.21.1) pour le lanceur Horizon.

## Principe

- Base neuve sur la branche `rewrite`. L'ancien port reste sur `main`.
- Une seule référence : le code source officiel de Create 6.0.10, tag `mc1.21.1-6.0.10`, commit `ac0c444d9828da3453ae8cc65338e8de063286fb`. Le JAR officiel sert pour les assets et les données ; il n'est pas versionné ici.
- Aucune fonctionnalité n'est marquée comme faite avant un test en jeu.
- Chaque écart avec Create est écrit. Pas de faux « 100 % ».

## Suivi

- [coverage/CHECKLIST.md](coverage/CHECKLIST.md) : tous les blocs, objets et registres à porter.
- [coverage/SUMMARY.md](coverage/SUMMARY.md) : les compteurs.
- [docs/SYSTEMS.md](docs/SYSTEMS.md) : les systèmes de jeu à couvrir, au-delà des blocs et objets.
- [ROADMAP.md](ROADMAP.md) : l'ordre de travail et les critères de fin de jalon.

## Régénérer l'inventaire

La source officielle et le JAR restent locaux, dans `target/` (ignoré par git) :

```
git clone --depth 1 --branch mc1.21.1-6.0.10 https://github.com/Creators-of-Create/Create.git target/reference/create-src
mkdir -p target/upstream
cp /chemin/vers/create-1.21.1-6.0.10.jar target/upstream/
python3 tools/inventory.py
```

Le script lit `target/reference/create-src` et `target/upstream/create-1.21.1-6.0.10.jar`, puis écrit `coverage/`. Les cases déjà cochées dans `CHECKLIST.md` sont conservées.

## Construire et tester

Les définitions d'objets dérivées sont ignorées par git ; les régénérer avant un build propre :

```
python3 tools/derive_assets.py
/home/noctyris/.local/bin/horizon-launcher native-build --instance create-test --trust-native-code mod
```

Le test en jeu se fait sur l'instance `create-test` (monde `rewrite-m1` pour M1 et les tranches 1 et 2 de M2).

## État

- M0 fait : base neuve, source officielle épinglée et inventaire complet généré.
- M1 fait et testé en jeu : mod natif chargé, bloc `create:andesite_casing` avec son objet, son icône, son nom français et son butin. Testé : placement, interaction main vide, minage au diamant avec butin et ramassage, minage sans bon outil sans butin, tags de minage, sauvegarde et rechargement.
- M2 en cours — tranche 1 faite et testée en jeu : `create:shaft`, `create:cogwheel`, `create:large_cogwheel` et `create:creative_motor` avec un réseau cinétique minimal (moteur 16 RPM, transmission coaxiale, engrenages petit/petit et petit/grand), placement orienté (axe de la face cliquée, facing du moteur selon le regard et l'accroupissement), rendu animé, butin et sauvegarde/rechargement. Tests en jeu : moteur +16/-16 RPM, chaîne coaxiale 16 RPM, petit/petit -16 RPM, petit/grand diagonal 8 RPM, mise à jour à la casse, minage et ramassage d'une roue dentée, tables de butin chargées pour les quatre blocs, sauvegarde et rechargement.
- M2 en cours — tranche 2 faite et testée en jeu : `create:gearbox`, l'objet `create:vertical_gearbox` (qui place `create:gearbox`), `create:gearshift` et `create:clutch`, avec alignement automatique sur les raccords voisins (sauf accroupissement), boîte à quatre côtés, inversion et coupure par redstone, `InputFace` synchronisé, rendu et butin. Tests en jeu : alignement arbre/roue dentée/moteur/boîte verticale et placement accroupi, placement de la boîte normale et des objets gearshift/clutch/vertical_gearbox, boîte verticale axe Z et boîte axe Y (vitesses et sens sur les côtés), gearshift et clutch non alimentés, gearshift alimenté (inversion), clutch alimentée des deux côtés (sortie arrêtée, `InputFace` west/east), coupure et retour à l'état initial, tables de butin des trois nouveaux blocs, minage et butin de la boîte, captures de rendu (boîte, gearshift, clutch) et rotation client de l'entrée seule sur clutch alimentée, sauvegarde et rechargement des blocs, vitesses, états `powered` et `InputFace`.

### Écarts et adaptations Horizon

- La table de butin de Create 6.0.10 utilise `{"condition":"minecraft:survives_explosion"}`. Horizon ne lit que `{"type":"minecraft:survives_explosion"}` ; la table locale est adaptée.
- Le clic droit main vide sur le boîtier affiche une action bar de test (`Create rewrite: andesite casing OK`) pour prouver le hook natif. Ce n'est pas un comportement de Create et ce sera remplacé.
- Les propriétés du bloc ne sont pas dans les assets 1.21.1 : `create:andesite_casing` utilise un gabarit `minecraft:andesite` avec la dureté, la résistance, l'outil requis et les sons de Create.
- Le réseau cinétique est recalculé par un BFS local dans chaque block entity à partir des états des blocs voisins, sans cache global et sans stress ni surcharge. Il couvre arbre, engrenages, moteur, boîte, inverseur et embrayage, mais pas les autres blocs cinétiques (variateur, roue, manivelle, etc.). L'embrayage alimenté coupe la transmission et prend sa vitesse du côté qui l'entraîne, avec le côté mémorisé dans `InputFace` en cas d'égalité ; si deux moteurs alimentent les deux côtés, chaque côté tourne avec son propre moteur.
- Le placement s'aligne sur les raccords cinétiques voisins (`getPreferredAxis`/`getPreferredFacing` de Create) pour arbre, engrenage, gearshift, clutch, moteur et boîte verticale. Sans accroupissement, l'axe vient du raccord voisin ; en accroupissement, l'axe d'un arbre/engrenage/gearshift/clutch vient de la face cliquée et le moteur garde le regard. La boîte normale `create:gearbox` se pose toujours avec `axis=y` ; l'objet `create:vertical_gearbox` choisit l'axe d'après les raccords horizontaux, ou perpendiculaire au regard s'il n'y en a pas.
- L'état `powered` de gearshift et clutch est relu à chaque tick via `level.has_neighbor_signal` (pas de hook `neighbor_changed`) ; le changement de propriété et de vitesse arrive donc au tick suivant.
- La table de butin de `create:gearbox` donne toujours `create:gearbox`, alors que Create 6.0.10 donne `create:vertical_gearbox` quand l'axe est X ou Z. Écart à corriger.
- Les sept blocs cinétiques ont des formes de collision simplifiées. Arbre, engrenages et moteur utilisent `ENTITYBLOCK_ANIMATED` et `draw.spin` ; la boîte utilise `ENTITYBLOCK_ANIMATED` avec le bloc et quatre demi-arbres (`create:block/shaft_half`) ; gearshift et clutch utilisent `render_shape: MODEL` pour le bloc (blockstate `powered`) et un block entity qui dessine deux demi-arbres (la clutch alimentée ne fait tourner que la face `InputFace`).

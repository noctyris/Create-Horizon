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

Le test en jeu se fait sur l'instance `create-test` (monde `rewrite-m1` pour M1).

## État

- M0 fait : base neuve, source officielle épinglée et inventaire complet généré.
- M1 fait et testé en jeu : mod natif chargé, bloc `create:andesite_casing` avec son objet, son icône, son nom français et son butin. Testé : placement, interaction main vide, minage au diamant avec butin et ramassage, minage sans bon outil sans butin, tags de minage, sauvegarde et rechargement.
- M2 en cours : cinétique, placement et réglages.

### Écarts et adaptations Horizon

- La table de butin de Create 6.0.10 utilise `{"condition":"minecraft:survives_explosion"}`. Horizon ne lit que `{"type":"minecraft:survives_explosion"}` ; la table locale est adaptée.
- Le clic droit main vide sur le boîtier affiche une action bar de test (`Create rewrite: andesite casing OK`) pour prouver le hook natif. Ce n'est pas un comportement de Create et ce sera remplacé.
- Les propriétés du bloc ne sont pas dans les assets 1.21.1 : le bloc utilise un gabarit `minecraft:andesite` avec la dureté, la résistance, l'outil requis et les sons de Create.

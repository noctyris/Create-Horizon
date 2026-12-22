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

## État

Étape 0 terminée : base neuve, source officielle épinglée et inventaire complet généré. Le code du mod reste à écrire (voir [ROADMAP.md](ROADMAP.md), jalon M1).

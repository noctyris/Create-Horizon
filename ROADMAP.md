# Feuille de route

Chaque jalon se termine par un test en jeu sur l'instance `create-test`. Un élément de la checklist ne se coche qu'après ce test.

## M0 — Base et inventaire (fait)

- Source officielle Create 6.0.10 épinglée : tag `mc1.21.1-6.0.10`, commit `ac0c444d9828da3453ae8cc65338e8de063286fb`.
- Inventaire généré : [coverage/CHECKLIST.md](coverage/CHECKLIST.md).
- Liste des systèmes : [docs/SYSTEMS.md](docs/SYSTEMS.md).

## M1 — Socle Horizon (fait)

- Nouveau module Rust vide qui compile et se charge dans Horizon avec le build natif épinglé.
- Registre de contenu : blocs, objets, block entities, blocs de base.
- Pipeline d'assets locaux depuis le JAR (textures, modèles, langues), sans livrer les assets de Create.
- Premier bloc test placé, cassé et sauvegardé/rechargé en jeu.
- Validé en jeu : `create:andesite_casing` (placement, interaction main vide, rendu et icône, nom français, minage au diamant avec butin et ramassage, minage sans bon outil sans butin, tags, sauvegarde/rechargement). Détails et écarts dans le README.

## M2 — Cinétique, placement et réglages (en cours)

- Validé en jeu (tranche 1) : `create:shaft`, `create:cogwheel`, `create:large_cogwheel` et `create:creative_motor` — placement orienté, réseau cinétique minimal (moteur 16 RPM, transmission coaxiale, rapports petit/petit et petit/grand), rendu animé, butin et sauvegarde/rechargement. Détails et écarts dans le README.
- Validé en jeu (tranche 2) : `create:gearbox`, l'objet `create:vertical_gearbox`, `create:gearshift` et `create:clutch` — alignement sur les raccords voisins, inversion/coupure redstone, `InputFace`, rendu et butin. Détails et écarts dans le README.
- Réseau cinétique complet : stress, surcharge, caches, solveur global ; le réseau local minimal avec boîte, inverseur et embrayage de base est fait.
- Blocs restants : variateur, roues à eau, moulins, manivelle, jauges, arbres et engrenages blindés, etc.
- Placement automatique sur les raccords existants : fait pour arbre, engrenages, boîte verticale, gearshift, clutch et moteur ; reste l'aperçu fantôme, la pose multiple et les autres blocs.
- Écran de réglage des valeurs (Value Settings) et boîtes de valeurs pour tous les blocs concernés.
- Courroies, tunnels, entonnoirs et dépôts (système de convoyage de base).

## M3 — Traitement, chaleur et fluides

- Presse, broyeur, meule, concasseurs, scie, foreuse, déployeur, ventilateur, bassin, mélangeur, marmite, brûleur à blaze, bec verseur, égouttoir.
- Tous les types de recettes (voir checklist) et assemblage séquencé.
- Tuyaux, tuyaux intelligents, pompes, vannes, réservoirs, réservoir créatif, poulie à boyau, chaudière et moteur à vapeur, sifflets.
- Fluides : potion, thé, miel, chocolat ; seaux et comportements liés.

## M4 — Logistique

- Entonnoirs, tunnels, chutes, chutes intelligentes, dépôts, coffre créatif, trappe à objets.
- Item Vault multibloc : 3×3, textures connectées, pose d'une couche, accès par entonnoir et comparateur.
- Colis : emballeur, ré-emballeur, filtres, adresses, stockage.
- Chain Conveyor : chaînes, animation, physique des colis, Frogports, boîtes aux lettres, trajets.
- Stock links, panneaux d'usine, requêteurs redstone, stock keepers, post-tickers.

## M5 — Contraptions

- Piston, têtes et tiges ; roulements mécanique, à vent et horloger ; poulies (corde, ascenseur, boyau) ; portique ; châssis linéaire et radial ; colle ; stickers.
- Assemblages : assemblage, démontage, collision, mouvement, acteurs (foreuse, scie, rouleau, moissonneuse, charrue, interfaces portables, contrôles, sièges, cloches).
- Stockage et fluides montés, wagonnets, attelages.

## M6 — Trains

- Rails, boggies, assemblage des trains, gares, signaux, observateurs, horaires.
- Contrôles de train, conduite, affichage à bord, sons et rendu.

## M7 — Redstone et affichage

- Liens redstone, émetteurs, récepteurs, contrôleur lié.
- Tubes Nixie, tableaux d'affichage et panneaux d'affichage, sources et cibles d'affichage.
- Observateur intelligent, interrupteur de seuil, observateur de contenu, levier analogique, rail de contrôle.
- Panneaux d'usine et requêteurs.

## M8 — Équipement et curiosités

- Clé anglaise, lunettes, réservoirs dorsaux, équipement de plongée, armure en carton et épée.
- Pistolet à patates, poudre de sable, pince extensible, baguette de symétrie, façonneur manuel.
- Boîtes à outils, presse-papiers, plans, schémas, listes de courses, filtres.
- Nourriture, boissons, cloches, sifflet à vapeur, objets hérités (composé chromatique, acier d'ombre, radiance raffinée).

## M9 — Schémas, décoration et finitions

- Table à schémas, canon à schémas, listes de matériaux, impression, gabarits.
- Palettes complètes (bois, pierres, cuivre patiné/ciré, vitres, portes, échelles, échafaudages, poutres), cuivre, bardeaux et tuiles.
- Blocs copieurs, encadrements, casings, planches, panneaux.
- Monde : minerai de zinc et minerai de zinc des abîmes, génération, butin, tags.
- Commandes, configuration, sons, particules, animations, Ponder, écrans et rendu final.

## Critères de fin

- Toutes les cases de [coverage/CHECKLIST.md](coverage/CHECKLIST.md) cochées après test en jeu.
- Tous les points de [docs/SYSTEMS.md](docs/SYSTEMS.md) validés.
- Aucun « stand-in » caché : chaque limite restante est écrite dans la documentation.

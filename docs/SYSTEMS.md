# Systèmes à couvrir

Cette liste complète l'inventaire des blocs et objets. Un système n'est validé que par un test en jeu.

## 1. Socle

- [x] Manifeste du mod, build natif épinglé et chargement dans Horizon.
- [ ] Registre de contenu : blocs, objets, block entities, entités, menus, fluides, recettes.
- [ ] Sauvegarde et rechargement des block entities, des inventaires et des données du monde.
- [ ] Synchronisation client/serveur des états, vitesses, valeurs et inventaires (vitesses et `InputFace` des blocs cinétiques vérifiés ; reste les autres valeurs et inventaires).
- [ ] Inventaires : items, fluides, limites de pile, insertion/extraction, comparateurs.
- [ ] Redstone : signaux, changements de voisins, alimentation, verrouillage (alimentation de gearshift et clutch vérifiée ; reste le reste).
- [ ] Pipeline d'assets local depuis le JAR (textures, modèles, langues, sons, polices), sans versionner les assets.
- [ ] Chargement des recettes, tags, tables de butin et données générées de Create 6.0.10 (tables de butin des sept blocs cinétiques vérifiées et tags de minage complétés ; reste le reste).
- [ ] Rendu : modèles JSON, blockstates, modèles partiels, rendu cinétique (Flywheel), rendu des entités, particules, animations.
- [ ] Interface : écrans de conteneurs, Value Settings, filtres, schémas, listes, boîtes à outils, presse-papiers, contrôleur lié, horaires, panneaux d'usine.
- [ ] Infobulles de lunettes, Ponder, sons, commandes, configuration.
- [x] Orientation de base validée en jeu : axe d'arbre/engrenage par face cliquée, facing du moteur selon le regard et l'accroupissement.
- [x] Placement aligné sur les raccords voisins validé en jeu (arbre, engrenages, boîte verticale, gearshift, clutch, moteur), y compris le placement accroupi.
- [ ] Placement : aperçu fantôme, ponts de bloc, pose multiple.

## 2. Cinétique

- [ ] Solveur du réseau cinétique complet : stress, surcharge, caches, boîtes de vitesses, variateurs, chaînes.
- [x] Réseau cinétique local validé en jeu : arbre, petit/grand engrenage, moteur créatif, boîte, inverseur et embrayage (vitesses, sens, rapports, inversion, coupure, casse, sauvegarde/rechargement).
- [ ] Stress : sources, consommateurs, impact, surcharge, vitesses maximales.
- [x] Arbre, petit engrenage et grand engrenage.
- [x] Boîte de vitesses et boîte de vitesses verticale (`create:gearbox`, objet `create:vertical_gearbox`) : alignement, quatre côtés, axes Y et Z, rendu, butin de base ; butin `vertical_gearbox` non spécialisé.
- [ ] Arbres et engrenages blindés (andésite, laiton, bois), caissons et textures connectées.
- [x] Moteur créatif.
- [ ] Roue à eau, roue à aubes, manivelle, roulement à vent et voiles.
- [x] Embrayage et inverseur (`create:clutch`, `create:gearshift`) : alignement, redstone, coupure, inversion, `InputFace`, rendu et butin.
- [ ] Inverseur à chaîne réglable, variateur de vitesse, variateur de rotation.
- [ ] Compteur de vitesse, stressomètre, tachymètre.
- [ ] Volant d'inertie, table tournante, arbre motorisé, arbre de transmission.
- [ ] Courroies : pose, connexion, verticales, mouvement des objets, entonnoirs de courroie, physics des objets.
- [ ] Chain Conveyor : roues, chaînes, animation de défilement, colis, physique, Frogports, adresses.
- [ ] Engrenage à crémaillère, commandes de valeur des moteurs et boîtes de réglage.
- [ ] Bras mécanique : sélection des entrées/sorties, modes, verrouillage redstone, danse.

## 3. Traitement et chaleur

- [ ] Presse, bassin, mélangeur/compacteur, meule, concasseurs, scie, foreuse, déployeur.
- [ ] Ventilateur encastré : poussée, aspiration, lavage, fumage, cuisson, flammes et résistance au feu.
- [ ] Bec verseur, égouttoir à objets, chaudière, réservoir de fluide, poulie à boyau.
- [ ] Brûleur à blaze : combustible, niveaux de chaleur, gâteau de blaze, gâteau créatif.
- [ ] Recettes : conversion, broyage, découpe, meulage, bassin, mélange, compactage, pressage, polissage au sable, lavage, hantise, déploiement, remplissage, vidange, application manuelle, artisanat mécanique, assemblage séquencé, teinture de boîte à outils, copie d'objet.
- [ ] Recettes générées : bois, béton, compatibilité minerais, métaux, données de recettes manuelles.
- [ ] Moteur à vapeur, niveaux de chaudière, sifflet à vapeur, stress et rendement.

## 4. Fluides

- [ ] Tuyaux à fluides, tuyaux droits, tuyaux en verre, tuyaux encastrés, tuyaux intelligents.
- [ ] Pompes, vannes, vannes intelligentes, embouts ouverts et effets.
- [ ] Réservoirs, réservoirs créatifs, vitres, niveaux de fluide, textures connectées.
- [ ] Poulie à boyau, tuyaux montés, transferts de fluides par entonnoirs/chutes/dépôts.
- [ ] Fluides : potion, thé, miel, chocolat ; fluides virtuels, seaux, compatibilité.
- [ ] Fluides dans les contraptions et les interfaces portables.

## 5. Logistique

- [ ] Entonnoirs andésite/laiton, entonnoirs de courroie, filtres, extraction, temps d'attente.
- [ ] Tunnels andésite/laiton, croisements, filtres, priorités.
- [ ] Chutes, chutes intelligentes, entonnoirs de sortie.
- [ ] Dépôts, dépôts créatifs, trappes à objets, tables de tissu.
- [ ] Item Vault : fusion en grand volume, 3×3, capacités, accès complet, textures connectées, pose d'une couche, comparateur.
- [ ] Coffre créatif, observation intelligente, interrupteur de seuil, observateur de contenu.
- [ ] Paquets : emballeur, ré-emballeur, colis, adresses, filtres de paquets, stockage, déballage.
- [ ] Chain Conveyor et logistique des paquets : trajets, Frogports, boîtes aux lettres, correspondance d'adresses.
- [ ] Stock links, panneaux d'usine, requêteurs redstone, stock keepers, post-tickers, listes de courses.
- [ ] Boîtes à outils, presse-papiers, filtres, listes de tâches.

## 6. Redstone et affichage

- [ ] Liens redstone, émetteurs, récepteurs, fréquences, contrôleur lié.
- [ ] Tubes Nixie, couleurs, affichage, sources d'affichage.
- [ ] Liens d'affichage, panneaux d'affichage, tableaux d'affichage, texte, sources et cibles (signes, pupitres, lumières).
- [ ] Levier analogique, loquet alimenté, rail de contrôle, contacts redstone, diodes.
- [ ] Observateur intelligent, interrupteur de seuil, observateur de contenu, cloche de bureau.
- [ ] Panneaux d'usine, requêteurs redstone, catégories, requêtes.

## 7. Contraptions

- [ ] Assemblage : colle, châssis linéaire/radial, stickers, piston mécanique, têtes, tiges.
- [ ] Roulements : mécanique, à vent, horloger ; poulies : corde, ascenseur, boyau ; portique.
- [ ] Wagonnets : assembleur, attelage, wagonnet contraption, fourneau, coffre.
- [ ] Entités de contraption : orientée, stationnaire, portique, carriage, mouvements, collision, démontage.
- [ ] Acteurs : foreuse, scie, rouleau, moissonneuse, charrue, interfaces portables, contrôles, sièges, cloches.
- [ ] Comportements de mouvement et d'interaction, blocs portés, blocs fragiles, cultures, liquides.
- [ ] Stockage d'objets et de fluides montés, entonnoirs/chutes sur contraption.
- [ ] Rendu des contraptions, blocs en mouvement, acteurs, sons, particules.
- [ ] Commandes de contraption, clé anglaise, démontage rapide.

## 8. Trains

- [ ] Rails andésite, aiguillages, pentes, courbes, rails fantômes, matériaux de rails.
- [ ] Boggies : petits, grands, styles, essieux, roues.
- [ ] Assemblage des trains, attelage, longueur, vitesse, collision, stationnement.
- [ ] Gares, horaires, arrêts, contrôleurs de gare.
- [ ] Signaux, observateurs de train, signaux de bloc, distances de sécurité.
- [ ] Contrôles de train, cabine, conduite, affichage à bord.
- [ ] Rendu des trains, sons, particules, affichage des signaux.

## 9. Schémas

- [ ] Table à schémas, canon à schémas, liste de matériaux, stockage, progression.
- [ ] Schéma et plume, schéma vide, schéma, plan de fabrication, plans de recettes.
- [ ] Lecture/écriture de fichiers de schéma, placement, rotation, miroir, filtres d'état.
- [ ] Poudre à canon, coûts, blocs fragiles, entités, courroies, données de block entity.
- [ ] Rendu du canon et des schémas, commandes de contrôle.

## 10. Équipement et curiosités

- [ ] Clé anglaise : rotation, démontage, réglage, modes.
- [ ] Lunettes, lunettes d'ingénieur, réservoirs dorsaux, casques et bottes de plongée.
- [ ] Armure et épée en carton, armure en carton, teintures et décorations.
- [ ] Pistolet à patates, projectiles, tourelle.
- [ ] Poudre de sable, poudre de sable rouge, polissage manuel.
- [ ] Pince extensible, baguette de symétrie, façonneur manuel, terrain zapper.
- [ ] Nourriture et boissons : pain sucré, pomme au miel, baies au chocolat, thé du bâtisseur, barre de chocolat.
- [ ] Cloches : particulière, hantée, cloche de bureau ; sifflet à vapeur.
- [ ] Objets hérités : composé chromatique, acier d'ombre, radiance raffinée, obsidienne en poudre.
- [ ] Boîtes à outils, presse-papiers, plans, filtres, listes.

## 11. Décoration, palettes et matériaux

- [ ] Tous les blocs de palettes : bois, pierres, cuivre patiné/ciré, vitres, portes, trappes, échelles, échafaudages, poutres, clôtures, barreaux.
- [ ] Casings andésite, laiton, cuivre, cadre ferroviaire.
- [ ] Blocs copieurs : panneaux, marches, barres, portes, blocs, entités.
- [ ] Encadrements, supports, planches, panneaux, cloches, vitres, cheminées.
- [ ] Matériaux : andésite alliée, zinc, laiton, feuilles, pépites, lingots, poudres, briques, bardeaux et tuiles en cuivre.

## 12. Monde, données et finitions

- [ ] Minerai de zinc, minerai de zinc des abîmes, génération dans le monde, butin, tags.
- [ ] Tous les tags de blocs, objets, fluides, entités et recettes.
- [ ] Tables de butin, modèles de butin, conditions.
- [ ] Onglets créatifs, ordre et icônes.
- [ ] Commandes : `/create-schedule`, commandes de schéma, débogage.
- [ ] Configuration : stress, cinétique, logistique, trains, équipement, monde, client.
- [ ] Compatibilité des données sauvegardées et des mondes existants.
- [ ] Ponder, tutoriels, textes et traductions.
- [ ] Performances : tick serveur, rendu, réseau.

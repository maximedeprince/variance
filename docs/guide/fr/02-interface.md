# L'interface

Ce chapitre fait le tour de la fenêtre principale de Variance : la barre de menus et le contenu de chaque menu, le ruban et ses groupes, le navigateur, la zone des feuilles et le zoom, l'Inspecteur, la barre d'état, les notes autocollantes, la liste complète des raccourcis clavier et la fenêtre des préférences.

## Vue d'ensemble de la fenêtre

De haut en bas et de gauche à droite :

- la **barre de menus** (Fichier, Édition, Affichage, Feuille, Analyse, Format, Objets, Outils, Aide), avec quatre boutons à son extrémité droite : aide (F1), thème clair ou sombre, affichage de l'Inspecteur et galerie ;
- le **ruban**, une barre d'outils en huit groupes nommés (Projet, Édition, Feuilles, Analyses, Format, Annoter, Police, Sortie) ;
- le **navigateur**, panneau de gauche, qui liste les feuilles du projet par section ;
- la **zone des feuilles**, au centre, qui affiche la feuille active (table, notes, résultats, graphe ou planche) ;
- l'**Inspecteur**, panneau de droite, masqué par défaut, qui montre les propriétés de la feuille active et de la sélection ;
- la **barre d'état**, en bas, avec la navigation entre feuilles, la position du curseur, les messages et le zoom.

Le navigateur et l'Inspecteur se redimensionnent en faisant glisser leur bord. **Affichage › Ruban**, **Affichage › Navigateur**, **Affichage › Inspecteur** et **Affichage › Barre d’état** affichent ou masquent le ruban, les deux panneaux et la barre d'état. Une coche (✔) devant ces commandes indique qu'ils sont affichés.

Toutes les commandes passent par le même mécanisme : un élément de menu, un bouton du ruban, un raccourci clavier ou un élément de menu contextuel portant le même nom font exactement la même chose. Les commandes qui ne s'appliquent pas à la feuille active sont grisées.

Les fenêtres de dialogue s'ouvrent au milieu de la fenêtre principale ; une seule est ouverte à la fois (en ouvrir une autre remplace la précédente). La plupart se ferment par **OK**, **Annuler**, **Fermer** ou leur case de fermeture ; certaines, comme **Type et format de table**, appliquent chaque modification aussitôt.

## La barre de menus

Les menus sont toujours les mêmes, sauf **Format**, dont le contenu suit le type de la feuille active.

### Fichier

| Commande | Raccourci | Rôle |
|---|---|---|
| **Nouveau projet** | Ctrl+N | remplace le projet par un projet vide et ouvre la fenêtre Démarrer |
| **Nouvelle table…** | | fenêtre Démarrer : ajoute une table (et son graphe) au projet ouvert |
| **Ouvrir…** | Ctrl+O | ouvre un projet (.var), un modèle (.vart), un fichier d’échange XML (.xml, .pzfx) ou les tables, notes et graphes liés d’un fichier Prism (.prism, .prismt) |
| **Fichiers récents** | | les dix derniers fichiers |
| **Ajouter des feuilles d’un fichier…** | | ajoute au projet ouvert les feuilles d'un autre projet ou d'un fichier d'échange |
| **Enregistrer** | Ctrl+S | enregistre le projet |
| **Enregistrer sous…** | Ctrl+Maj+S | enregistre sous un autre nom |
| **Autres enregistrements** | | **Copie du projet…**, **Comme modèle…**, **Comme exemple…**, **Feuilles liées en projet…**, **Feuilles liées en méthode…**, **Renommer le fichier…** |
| **Importer des données…** | | importe un fichier texte ou un classeur |
| **Exporter › Cette feuille…** | Ctrl+Maj+E | exporte la feuille : graphes et planches en PDF, SVG, EPS, EMF, WMF, PNG, TIFF, JPEG, BMP ou PCX ; tables et résultats en CSV, texte, XML ou HTML, par la fenêtre **Exporter la table** ; notes en texte, PDF ou Word |
| **Exporter › Tous les graphes…**, **Toutes les planches…** | | exporte tous les graphes (ou toutes les planches) en fichiers PDF, dans un dossier |
| **Exporter › Vers PowerPoint**, **Vers Word** | Ctrl+Maj+P, Ctrl+Maj+W | crée une présentation .pptx ou un document .docx avec la feuille active |
| **Courriel** | | **Projet**, **Feuilles liées** ou **Feuille active** : prépare un message électronique |
| **Imprimer…** | Ctrl+P | fenêtre **Imprimer** : quoi imprimer, imprimante ou fichier PDF |
| **Imprimer en PDF…** | | la même fenêtre, réglée sur un fichier PDF |
| **Imprimante…** | | réglages de l'imprimante du système |
| **Fermer** | Ctrl+W | ferme le projet (Ctrl+F4 aussi) |
| **Tout fermer** | | ferme le projet (un seul projet est ouvert à la fois) |
| **Quitter** | Ctrl+Q | quitte Variance |

L'enregistrement, l'ouverture et les modèles sont décrits au chapitre « Premiers pas » ; l'import, l'export, l'impression et les documents Office au chapitre « Import, export, impression ».

### Édition

| Commande | Raccourci | Rôle |
|---|---|---|
| **Annuler** (suivi du nom de l'opération) | Ctrl+Z | annule la dernière opération |
| **Rétablir** (suivi du nom de l'opération) | Ctrl+Y | rétablit l'opération annulée |
| **Couper**, **Copier**, **Coller** | Ctrl+X, Ctrl+C, Ctrl+V | presse-papiers : cellules d'une table, objets d'un graphe ou d'une planche, texte des notes ; **Copier** copie aussi l'onglet affiché d'une feuille de résultats |
| **Coller transposé** | | colle en échangeant lignes et colonnes (tables, constantes des notes) |
| **Collage spécial…** | Ctrl+Maj+V | colle dans une table avec des options (séparateur, titres, lignes à ignorer…) |
| **Sélectionner › Tout**, **Colonne**, **Ligne** | Ctrl+A, Ctrl+Espace, Maj+Espace | sélection dans une table (**Tout** sélectionne aussi tous les objets d'un graphe ou d'une planche) |
| **Rechercher…** | Ctrl+F | cherche un texte ou une valeur dans tout le projet |
| **Exclure ou inclure des valeurs** | Ctrl+Maj+D | exclut ou réintègre les valeurs sélectionnées (tables, tables de sortie des résultats) |
| **Effacer** | Suppr | efface la sélection |
| **Lignes et colonnes** | | **Insérer des lignes ou colonnes…**, **Supprimer des lignes ou colonnes…**, **Remplir par une série…** (suite arithmétique ou géométrique), **Trier par X**, **Trier par libellé de ligne**, **Inverser les lignes**, **Noms des colonnes…** (titres de la colonne X, des séries et des sous-colonnes), **Ajouter une sous-colonne**, **Supprimer le jeu de données** |

La fenêtre **Rechercher** cherche dans les noms des feuilles, les titres des séries et des lignes, les valeurs des cellules, les notes, les textes des graphes et les résultats. Tapez le texte, puis **Rechercher** ou Entrée ; « N résultat(s) » donne le nombre de résultats, chacun étant un lien. Un clic ouvre la feuille ; pour une cellule de table, le curseur s'y place.

### Affichage

| Commande | Raccourci | Rôle |
|---|---|---|
| **Thème › Clair**, **Sombre**, **Selon le système** | | thème clair, thème sombre, ou celui du système |
| **Langue › Système (auto)**, **English**, **Français** | | change la langue de l'interface à chaud sans redémarrer |
| **Zoom › Zoom avant**, **Zoom arrière** | Ctrl+= (ou Ctrl++), Ctrl+- | zoom par pas de 25 % |
| **Zoom › Taille réelle (100 %)** | Ctrl+0 | zoom 100 % |
| **Zoom › Ajuster à la page** | | règle le zoom pour voir toute la page du graphe ou de la planche |
| **Zoom › 10%** à **1000%** | | zoom fixe (10, 50, 75, 150, 200, 400, 600, 800 ou 1000 %) |
| **Feuille unique** / **Galerie** | | affichage de la feuille ou galerie de vignettes de la section |
| **Vue scindée** | | **Une feuille**, **Deux feuilles superposées**, **Deux feuilles côte à côte** |
| **Ruban**, **Navigateur**, **Inspecteur**, **Barre d’état** | | affichent ou masquent ces parties de la fenêtre |
| **Règles**, **Grille** | | règles et grille d'alignement autour des graphes et des planches |
| **Libellés de lignes** | | affiche ou masque la colonne des étiquettes de lignes des tables |
| **Aller à** | Alt+1 à Alt+5 | va à la première feuille de **Tables**, **Notes**, **Résultats**, **Graphes** ou **Planches** ; **Feuille précédente** (Ctrl+Page préc.), **Feuille suivante** (Ctrl+Page suiv.), puis la liste de toutes les feuilles |
| **Onglet de résultats** | Ctrl+1 à Ctrl+3 pour les trois premiers | onglets de la feuille de résultats active |
| **Réafficher les alertes masquées** | | réaffiche les alertes que vous aviez choisi de ne plus voir |

En vue partagée, le premier volet montre la feuille active ; le second a sa propre liste « Choisir une feuille » (toutes les feuilles du projet) et un bouton ✖ (« Revenir à une seule feuille »). Seule la feuille active se modifie : le second volet sert à consulter, par exemple la table pendant que vous travaillez sur son graphe.

### Feuille

| Commande | Raccourci | Rôle |
|---|---|---|
| **Nouvelle table…** | | fenêtre Démarrer : nouvelle table et son graphe |
| **Nouvelle table sans graphe…** | | la même fenêtre, avec **Tracer aussi son graphe** décoché |
| **Nouvelles notes** | | nouvelle feuille de notes (« Project notes ») |
| **Nouvelle analyse…** | | fenêtre **Choisir une analyse** |
| **Nouveau graphe…** | | fenêtre **Nouveau graphe** pour la table affichée (ou celle du graphe ou des résultats affichés) |
| **Nouvelle planche…** | | fenêtre **Disposer les graphes sur une planche** |
| **Dupliquer la feuille** | | copie la feuille active |
| **Renommer…** | F2 | renomme la feuille active |
| **Supprimer…** | | supprime la feuille active ou les feuilles sélectionnées, après confirmation |
| **Réorganiser les feuilles…** | | change l'ordre des feuilles d'une section |
| **Verrouiller la feuille** | | verrouille ou déverrouille la feuille active (ni recalcul, ni modification) |
| **Étiquette de couleur** | | étiquette de couleur des feuilles sélectionnées dans le navigateur |
| **Liens entre feuilles…** | | tables liées à un fichier : mise à jour, rupture du lien, import lié |
| **Feuilles liées** | | les commandes qui agissent sur les feuilles liées à la feuille active (ci-dessous) |

La fenêtre **Réorganiser les feuilles** montre les feuilles d'une section (choisie par les onglets du haut) avec trois boutons par feuille : ⏶ (**Monter**), ⏷ (**Descendre**) et ⏫ (**Placer en tête**).

Les feuilles liées sont une table, ses analyses, leurs graphes, les planches qui les montrent et les notes rattachées à la table. Le sous-menu **Feuille › Feuilles liées** agit sur celles de la feuille active :

- **Galerie des feuilles liées** : vignettes de toutes les feuilles liées ;
- **Dupliquer les feuilles liées…** (copies nommées « Copy of … »), **Copier les feuilles liées avec une table vide…** (les mêmes analyses et graphes, prêts pour de nouvelles données) et **Réutiliser les analyses et graphes d’une autre table…** (les analyses et graphes d'une autre table, reconstruits sur la table active) ;
- **Étiquette pour toute la famille** : une même étiquette de couleur pour toutes les feuilles liées ;
- **Enregistrer en projet…** (nouveau projet .var) et **Enregistrer en méthode…** (modèle .vart de ces feuilles) ;
- **Imprimer** (fenêtre **Imprimer**, réglée sur les feuilles liées) et **Courriel** ;
- **Supprimer les feuilles liées…** : les supprime toutes après confirmation.

Une planche qui montre des graphes de plusieurs tables est liée à chacune d'elles, mais ne relie pas ces tables entre elles.

### Analyse

- **Choisir une analyse…** : la fenêtre de choix de l'analyse et des données (voir « Premiers pas »).
- **Quel test choisir ?** : quelques questions mènent à l'analyse, à ses réglages et au type de table, même quand le projet n'a pas encore de table (voir « Choisir une analyse »).
- **Récents** : les analyses lancées récemment (huit au plus), grisées si elles ne s'appliquent pas à la table active.
- Un sous-menu par famille, qui liste ses analyses : **Préparer les données**, **Décrire et explorer**, **Courbes et régression**, **Comparer des groupes**, **Accord et diagnostic**, **Survie**, **Classification**, **Simuler**. Choisir une analyse ouvre directement ses réglages pour la table active (la table affichée, celle du graphe affiché, ou la première table de sortie des résultats affichés). Les analyses qui ne conviennent pas au type de la table sont grisées.
- **Paramètres d’analyse…** (Ctrl+Maj+A) : rouvre les réglages de l'analyse affichée, ou de l'analyse dont le graphe affiché montre la courbe ou les résultats.
- **Tout recalculer** (F9) : recalcule toutes les analyses du projet.
- **Relancer la simulation** (Maj+F9) : tire de nouveaux nombres aléatoires pour une analyse de la famille Simuler.
- **Équations personnalisées…** : les équations que vous avez écrites pour la régression non linéaire.

Les 61 analyses, famille par famille :

| Famille | Analyses |
|---|---|
| Préparer les données | Transformation ; Remise à l’échelle de X (concentrations) ; Normalisation ; Sous-échantillonnage des lignes ; Soustraction d’une ligne de base et calculs entre colonnes ; Transposition de la table ; Part du total ; Détection des valeurs aberrantes ; Restructuration de la table ; Filtrage des lignes et calcul de variables |
| Décrire et explorer | Statistiques descriptives ; Résumé par ligne ; Corrélation ; Corrélation partielle ; Distribution de fréquences ; Tests de normalité ; Fréquences observées et attendues ; Lissage, dérivée et intégrale d’une courbe ; Aire sous la courbe ; Analyse en composantes principales (ACP) ; Valeurs P multiples (FDR) |
| Courbes et régression | Régression non linéaire ; Interpolation sur une courbe d’étalonnage ; Régression linéaire simple ; Régression logistique simple ; Courbe de lissage (spline, LOWESS) ; Régression de Deming ; Régression de Passing-Bablok ; Régression linéaire multiple ; Régression logistique multiple ; Régression de Cox à risques proportionnels ; Courbe d’une fonction |
| Comparer des groupes | Comparaisons de deux groupes ; Tests sur un échantillon ; Tests d’équivalence et de non-infériorité ; ANOVA à un facteur ; ANOVA à deux facteurs ; ANOVA à trois facteurs ; Analyse de covariance (ANCOVA) ; Tests t ligne par ligne ; Test t emboîté ; ANOVA emboîtée à un facteur ; Tests sur une table de contingence ; Test de McNemar (proportions appariées) ; Test Q de Cochran (proportions répétées) ; Tables 2×2 stratifiées (Cochran-Mantel-Haenszel) |
| Accord et diagnostic | Kappa de Cohen (deux évaluateurs) ; Kappa de Fleiss (plusieurs évaluateurs) ; Corrélation intraclasse (ICC) ; Concordance de Lin ; Concordance de Bland-Altman ; Alpha de Cronbach et oméga de McDonald ; Courbe ROC ; Comparer des courbes ROC (DeLong) |
| Survie | Courbes de survie (Kaplan-Meier) |
| Classification | Classification hiérarchique ; Classification par k-moyennes |
| Simuler | Données XY aléatoires ; Groupes aléatoires ; Table 2×2 aléatoire ; Simulation de Monte-Carlo |

Le chapitre « Tables de données » indique quelles analyses conviennent à chaque type de table ; le tutoriel de statistiques décrit chacune d'elles.

### Format

Le menu Format regroupe la mise en forme de la feuille active ; son contenu dépend du type de feuille. Sans feuille active, il affiche « Sélectionner une feuille ».

Sur une **table de données** :

- **Type et format de table…** : type de table, formats de X et de Y, réplicats, lignes, titres, séries ;
- **Format des nombres…** : nombre de décimales affichées ;
- **Largeur des colonnes…** : largeur des colonnes de données ;
- **Style des points…** : couleur, symbole et taille de points (ou de barres) particuliers dans tous les graphes de ces valeurs ;
- **Couleur de cellule** : couleur de fond des cellules sélectionnées (Jaune, Rouge, Bleu, Vert, Violet, Orange, Beige, Gris, Aucun) ;
- **Agrandir le texte** (Ctrl+Maj+.) et **Réduire le texte** (Ctrl+Maj+,) : taille du texte des tables.

Sur une **feuille de résultats** : **Paramètres d’analyse…** (Ctrl+Maj+A), **Données analysées…**, **Décimales…** (chiffres significatifs et format des valeurs P), **Style des points…** et **Couleur de cellule** (couleur de la cellule de résultats sélectionnée).

Sur un **graphe** : **Type de graphe…** (fenêtre **Type de graphe**) et le sous-menu **Type de graphe** (un sous-menu par type de table, par exemple « Pour tables XY ») ; **Jeux de données tracés…** (quelles séries sont tracées, et dans quel ordre) ; **Style des jeux de données…** (**Formater le graphe**) ; **Axes** (**Cadre et croisement…**, **Axe X…**, **Axe Y…**, **Second axe Y…**, **Titres des axes…** : onglets de **Formater les axes**) ; **Palette** (**Palette suivante**, **Palette précédente**, vos palettes, puis les palettes intégrées) et **Modifier les palettes…** ; **Couleur de fond…**, **Couleur de la zone de tracé…** ; **Harmoniser sur un graphe modèle…** ; **Ordre et orientation** (**Inverser les jeux de données**, **Inverser la légende**, **Inverser les lignes**, **Permuter lignes et colonnes**, **Barres horizontales / verticales**) ; **Valeurs sur les barres**, **Droite Y = X** ; **Taille du graphe** (**Plus petit**, **Plus grand**, **Taille exacte…**) ; **Paramètres d’analyse…** (Ctrl+Maj+A) et **Relancer la simulation** (Maj+F9).

Sur une **planche** : **Grille des graphes…**, **Format de page…**, **Portrait / Paysage** et **Couleur de fond…**.

Sur des **notes** : **Rattacher à une table…**, **Police du texte…**, **Format du texte…**, **Texte sélectionné** (**Gras** Ctrl+B, **Italique** Ctrl+I, **Souligné** Ctrl+U, **Exposant** Ctrl+Maj+=, **Indice** Ctrl+=, **Police à chasse fixe**), **Agrandir le texte**, **Réduire le texte** et **Importer du texte…**.

Les commandes des graphes et des planches sont détaillées aux chapitres « Graphes » et « Planches, résultats et feuilles de notes ».

### Objets

Ce menu place des objets sur un graphe ou une planche et les arrange (textes, formes, images, tables incorporées, graphes placés sur une planche) :

- **Insérer** : **Texte**, **Zone de texte**, **Ligne**, **Flèche**, **Ligne annotée**, **Rectangle**, **Ellipse**, **Arc**, **Équation (texte LaTeX)** ;
- **Image…** (PNG, JPEG, GIF, BMP, TIFF, TGA, ICO, PCX), **Table incorporée…** (table de données ou de résultats, tenue à jour), **Valeur de notes ou résultats…** (texte lié à une constante des notes ou à un résultat), **Ajouter un graphe…** (sur une planche) ;
- **Caractère spécial** : **Lettres grecques…**, **Symboles mathématiques…**, **Lettres accentuées…**, **Pictogrammes…**, **Tout caractère Unicode…** ;
- annotations issues des analyses : **Barres de significativité…**, **Lettres de groupes…**, **Tableau des sujets à risque** ;
- **Note autocollante** (jaune, rouge, bleue, verte, violette ou orange) et **Pièces jointes et mémos vocaux…** (enregistrer un mémo vocal au micro, joindre un fichier) ;
- **Aligner** (**Gauche**, **Centre**, **Droite**, **Haut**, **Milieu**, **Bas**) et **Répartir** (**Horizontalement**, **Verticalement**) ;
- sur une planche seulement : **Aligner les axes X**, **Aligner les axes Y** (aligne exactement les axes des graphes), **Centrer sur la page**, **Même taille pour tous les graphes** ;
- **Mettre au premier plan**, **Mettre à l’arrière-plan**, **Grouper** (Ctrl+G), **Dégrouper** (Ctrl+Maj+G), **Verrouiller / déverrouiller**, **Dupliquer** (Ctrl+D), **Supprimer** (Suppr), **Position et taille…** ;
- **Déplacer d’un pas** (**Gauche**, **Droite**, **Haut**, **Bas**) : déplace d'un point ; au clavier, les flèches déplacent d'un point et Maj+flèches de dix points.

### Outils

- **Palette de commandes…** (Ctrl+K / Cmd+K) : recherche floue et exécution au clavier de toute feuille, commande, analyse statistique, thème ou langue ; les analyses se trouvent aussi par des mots courants (« comparer 3 groupes ») ;
- **Calculateurs…** : calculs rapides sans table (**Valeur P d’une statistique**, **Valeurs critiques**, **Statistiques descriptives**, **IC d’une moyenne**, **IC d’une proportion**, **Test t depuis moyenne, ET, n**, **Tableau 2×2 (Fisher, RR, OR)**, **Puissance et taille d’échantillon** pour tests t, deux proportions, ANOVA à un facteur, corrélation et survie log-rank) ;
- **Scripts** : **Éditeur de scripts…** et **Exécuter un fichier script…** (voir « Import, export, impression ») ;
- **Vérifier l’export XML…** : liste ce qui serait perdu à l'export vers le format d'échange XML ;
- **Associer les fichiers .var** : associe les fichiers .var et .vart à Variance ;
- **Préférences…** : préférences de Variance.

### Aide

- **Guide d’utilisation** (F1), **Tutoriel de statistiques**, **Ajustement de courbes**, **Astuces** : les guides intégrés ;
- **Raccourcis clavier** : la fenêtre des raccourcis clavier ;
- **Ouvrir le projet de démonstration** : remplace le projet par le projet de démonstration ;
- **Citer Variance** : la citation, avec un bouton **Copier la citation** ;
- **Vérifier les mises à jour…** : vérification manuelle sur GitHub Releases (Variance ne se connecte jamais tout seul) ;
- **À propos de Variance** : version, auteur, licence, nombre d'analyses et d'équations de la bibliothèque.

## Le ruban

Le ruban, sous la barre de menus, rassemble les commandes courantes en huit groupes nommés. Ses boutons sont des icônes (seul **Analyser** porte un texte) : survolez-les pour lire leur infobulle, qui donne leur rôle et, s'il existe, leur raccourci. Un petit chevron à droite d'un bouton indique qu'il ouvre un menu. Les boutons qui ne s'appliquent pas à la feuille active sont grisés. Si la fenêtre est trop étroite, le ruban défile horizontalement. **Affichage › Ruban** le masque.

| Groupe | Boutons, de gauche à droite |
|---|---|
| Projet | nouveau (menu : **Nouveau projet** Ctrl+N, **Nouvelle table…**, **Ouvrir le projet de démonstration**) ; ouvrir (menu : **Ouvrir…** Ctrl+O et les huit derniers fichiers) ; enregistrer (Ctrl+S) ; enregistrer sous (menu : **Enregistrer sous…** Ctrl+Maj+S, **Enregistrer une copie…**, **Enregistrer comme modèle…**) ; importer des données d'un fichier texte ou d'un classeur |
| Édition | annuler (Ctrl+Z) et rétablir (Ctrl+Y), dont les infobulles nomment l'opération ; couper (Ctrl+X), copier (Ctrl+C), coller (Ctrl+V) ; options de collage (menu : **Coller transposé**, **Collage spécial…** Ctrl+Maj+V) |
| Feuilles | nouvelle feuille (menu : **Nouvelle table…**, **Nouveau graphe de ces données**, **Nouvelle planche…**, **Nouvelle feuille de notes**, **Note autocollante**) ; dupliquer (menu : **Dupliquer la feuille**, **Dupliquer les feuilles liées…**, **Réutiliser les analyses et graphes d’une autre table…**, **Copier les feuilles liées avec une table vide…**) ; supprimer la ou les feuilles sélectionnées ; étiquette de couleur (menu de couleurs) ; verrouiller (« Verrouiller la feuille : ni recalcul ni modification » ; le bouton reste enfoncé tant que la feuille est verrouillée) ; fichiers et mémos vocaux joints à la feuille |
| Analyses | première rangée : six analyses directes (régression non linéaire, régression linéaire simple, test t, ANOVA à un facteur, survie de Kaplan-Meier, statistiques descriptives) ; seconde rangée : **Analyser** (fenêtre **Choisir une analyse**), réglages de l'analyse affichée (Ctrl+Maj+A), recalcul de toutes les analyses, nouvelle simulation (Maj+F9) |
| Format | type de graphe (menu des types adaptés à la table) ; mise en forme du graphe (**Formater le graphe**) ; palette (menu : **Palette précédente**, **Palette suivante**, **Modifier les palettes…**, liste des palettes) ; aligner des graphes sur un exemple ; tri des lignes (menu : **Trier par X**, **Trier par libellé de ligne**, **Inverser les lignes**) ; exclusion de valeurs (Ctrl+Maj+D) ; décimales affichées ; **Style des points** |
| Annoter | texte ; zone de texte ; ligne (menu : **Ligne**, **Flèche**, **Ligne annotée**) ; forme (menu : **Rectangle**, **Ellipse**, **Arc**) ; disposition (menu : **Gauche**, **Centre**, **Droite**, **Haut**, **Milieu**, **Bas**, **Répartir horizontalement**, **Répartir verticalement**, **Grouper**, **Dégrouper**, **Verrouiller / déverrouiller**, **Mettre au premier plan**, **Mettre à l’arrière-plan**) ; image ; équation (texte avec commandes LaTeX : x^{2}, CO_{2}) ; valeur des notes ou d'un résultat, tenue à jour ; table incorporée, tenue à jour ; caractères spéciaux (menu : **Lettres grecques…**, **Symboles mathématiques…**, **Lettres accentuées…**, **Pictogrammes…**, **Tout caractère Unicode…**) ; annotations issues des analyses (menu : **Barres de significativité…**, **Lettres de groupes…**, **Tableau des sujets à risque**) |
| Police | police (**Arial** sans-serif, **Times New Roman** / **Georgia** serif ou **Courier New** chasse fixe) ; taille (6 à 48 points) ; couleur du texte (menu de huit couleurs) ; plus grand (Ctrl+Maj+.) et plus petit (Ctrl+Maj+,) ; gras (Ctrl+B), italique (Ctrl+I), souligné (Ctrl+U) ; exposant (Ctrl+Maj+=) et indice (Ctrl+=), pour les notes ; alignement des textes (menu : **Gauche**, **Centre**, **Droite**) |
| Sortie | exporter la feuille (Ctrl+Maj+E) ; imprimer la feuille (Ctrl+P) ; imprimante et mise en page ; courriel (menu : **Envoyer la feuille (PDF) par e-mail…**, **Envoyer le projet par e-mail…**) ; export vers PowerPoint (Ctrl+Maj+P) ; export vers Word (Ctrl+Maj+W) ; copier la feuille dans le presse-papiers (sous Windows, les graphes et planches sont copiés à la fois en EMF vectoriel et en PNG 300 dpi ; les tables et résultats en texte séparé par des tabulations) |

Remarques :

- les outils de dessin (texte, zone de texte, ligne, forme) restent enfoncés pendant que vous tracez l'objet à la souris ; un second clic sur le même bouton, un clic droit ou Échap quittent l'outil ;
- le groupe Police agit sur les objets texte sélectionnés d'un graphe ou d'une planche, ou sur le texte des notes ; les familles sans-serif, serif et chasse fixe sont disponibles à l'écran et dans tous les exports ;
- les caractères spéciaux du groupe Annoter sont aussi disponibles dans les notes.

À l'extrémité droite de la barre de menus, quatre boutons complètent le ruban : l'aide (F1), le thème (une lune, « Passer au thème sombre », ou un soleil, « Passer au thème clair »), l'Inspecteur (« Afficher ou masquer l’Inspecteur ») et la galerie (« Galerie des feuilles de cette section »).

## Le navigateur

Le navigateur, à gauche, est le sommaire du projet. En haut, « Projet » et le nom du fichier (une fois le projet enregistré) ; dessous, un champ de recherche ; puis les feuilles, rangées en cinq sections ; enfin, en bas, le volet des feuilles liées à la feuille active.

### Sections et feuilles

Les cinq sections sont, dans l'ordre : **Tables**, **Notes**, **Résultats**, **Graphes** et **Planches**. L'en-tête d'une section montre un triangle, une icône, le titre, le nombre de feuilles et, à droite, le bouton » qui ouvre la galerie de la section. Un clic sur l'en-tête replie ou déplie la section.

Chaque feuille occupe une ligne : son icône (selon le type de feuille) et son nom, abrégé par « … » s'il est trop long. La feuille active est surlignée et marquée d'une barre de couleur à gauche. À droite de la ligne, de petites marques signalent l'étiquette de couleur (un point coloré), le verrouillage (marque de verrou ; le nom est alors en italique) et les notes autocollantes (icône de note). Le nom d'une feuille de résultats s'affiche en rouge si l'analyse n'a pas pu être calculée ou si sa table a été supprimée. L'info-bulle d'une ligne rappelle la section et le nom, le nombre de notes autocollantes et, le cas échéant, « L’analyse n’a pas pu être calculée (voir la feuille de résultats) ».

Un clic sur une feuille l'affiche (et quitte la galerie si elle était affichée).

### Rechercher

Tapez quelques lettres dans le champ **Rechercher…** : seules les feuilles dont le nom contient ce texte (sans tenir compte des majuscules) restent affichées, dans toutes les sections. Entrée ouvre la première feuille trouvée. Effacez le texte pour tout revoir.

### Les entrées « Ajouter… »

Chaque section se termine par une entrée en italique, précédée d'un ⊕, qui crée une feuille de cette section : **Ajouter une table…** (fenêtre Démarrer), **Ajouter des notes…** (nouvelle feuille de notes), **Ajouter une analyse…** (fenêtre **Choisir une analyse**), **Ajouter un graphe…** (fenêtre **Nouveau graphe**) et **Ajouter une planche…** (fenêtre **Disposer les graphes sur une planche**). Elles sont masquées pendant une recherche.

### Galeries

Le bouton » d'un en-tête de section, **Affichage › Galerie** ou le bouton de galerie à droite de la barre de menus remplacent la feuille par une galerie : une vignette par feuille de la section (le rendu réel pour les graphes et les planches ; pour les autres feuilles, une icône et un résumé, par exemple « Table Un facteur, 12 lignes », « 3 onglet(s) » ou « 6 constante(s) »). Le titre indique la section (« Galerie - Graphes »). Un clic sur une vignette ouvre la feuille ; **Retour à la vue feuille** ou **Affichage › Feuille unique** reviennent à l'affichage normal. La galerie des feuilles liées (« Galerie des feuilles liées ») s'ouvre par **Feuille › Feuilles liées › Galerie des feuilles liées** ou par le bouton » du volet Feuilles liées.

### Le volet Feuilles liées

Quand d'autres feuilles sont liées à la feuille active, un volet **Feuilles liées** apparaît sous les sections, séparé par un trait : il liste, dans l'ordre du projet, toutes les feuilles liées (la table, ses analyses, leurs graphes, les planches qui les montrent, les notes rattachées). Un clic ouvre une feuille. Ce volet se replie comme une section et dispose de son propre bouton de galerie.

### Sélectionner plusieurs feuilles

- Ctrl+clic ajoute une feuille à la sélection, ou l'en retire ; la feuille active en fait toujours partie.
- Maj+clic sélectionne toutes les feuilles de la section entre la feuille active et la feuille cliquée.
- Un clic simple revient à une seule feuille.

Les commandes **Feuille › Supprimer…** (et le bouton de suppression du ruban), **Feuille › Étiquette de couleur** et **Fichier › Imprimer…** (choix « Les N feuilles sélectionnées dans le navigateur ») s'appliquent alors à toutes les feuilles sélectionnées, en une seule étape d'annulation.

### Glisser-déposer

- Faites glisser une feuille sur une autre feuille de la même section : un trait bleu montre où elle sera placée (avant ou après la ligne survolée) ; relâchez pour la déplacer. Pendant le glisser, le nom de la feuille suit le pointeur.
- Faites glisser un graphe du navigateur sur la page d'une planche affichée au centre : la page s'entoure d'un cadre bleu, et le graphe est placé à l'endroit où vous le relâchez (au plus la moitié de la largeur et de la hauteur de la page). Seuls les graphes peuvent être déposés sur une planche.

**Feuille › Réorganiser les feuilles…** permet aussi de réordonner les feuilles d'une section.

### Le menu contextuel

Un clic droit sur une feuille l'active (si elle ne faisait pas partie de la sélection, la sélection est remplacée) et ouvre ce menu :

- **Ouvrir une feuille liée** : les feuilles liées (ses données, ses analyses, ses graphes, ses planches) ;
- **Renommer la feuille** (F2) ;
- **Étiquette de couleur** : Jaune, Rouge, Bleu, Vert, Violet, Orange, Gris, Aucun ;
- **Verrouiller / déverrouiller la feuille** ;
- **Exporter…**, **Imprimer…** ;
- **Supprimer des feuilles…**, **Réorganiser les feuilles…** ;
- **Dupliquer la feuille**, **Dupliquer les feuilles liées…**, **Réutiliser les analyses et graphes d’une autre table…**, **Copier les feuilles liées avec une table vide…** ;
- pour une table ou des résultats : **Nouveau graphe de ces données** et **Nouvelle analyse…** ;
- **Note autocollante**, **Pièces jointes et mémos vocaux…** ;
- **Tout déplier**, **Tout replier** : déplie ou replie toutes les sections ;
- **Regrouper les résultats avec leur table** : voir plus bas.

### Renommer une feuille

Double-cliquez la feuille dans le navigateur, ou utilisez F2 (hors des tables, où F2 modifie la cellule), **Feuille › Renommer…** ou le menu contextuel. Dans la fenêtre **Renommer la feuille**, tapez le nom puis **OK** ou Entrée. Un nom ne peut pas être vide, et deux feuilles d'une même section ne peuvent pas porter le même nom (Variance refuse avec un message) : les noms désignent les feuilles dans les scripts, dans les textes reliés à des résultats et dans l'outil en ligne de commande.

### Étiquettes de couleur

Une étiquette de couleur (Jaune, Rouge, Bleu, Vert, Violet, Orange ou Gris ; Aucun pour l'enlever) marque une feuille d'un point coloré dans le navigateur, par exemple pour repérer les feuilles à vérifier ou celles qui vont dans un article. Elle se choisit dans **Feuille › Étiquette de couleur**, le menu contextuel ou le bouton d'étiquette du groupe Feuilles du ruban, pour toutes les feuilles sélectionnées ; **Feuille › Feuilles liées › Étiquette pour toute la famille** étiquette toutes les feuilles liées.

### Verrouiller une feuille

Une feuille verrouillée ne peut plus être modifiée, et des résultats verrouillés ne sont plus recalculés : leurs valeurs restent celles du moment du verrouillage, même si les données changent. Verrouillez une feuille par **Feuille › Verrouiller la feuille**, **Verrouiller / déverrouiller la feuille** du menu contextuel ou le bouton de verrou du ruban ; la même commande la déverrouille. Une feuille verrouillée a son nom en italique et une marque de verrou dans le navigateur ; la barre d'état affiche « VERROUILLÉE » et une table verrouillée porte « VERROUILLÉE · LECTURE SEULE » au-dessus de sa grille. Toute tentative de modification est refusée avec un message (« this sheet is locked » ; pour des résultats, « these results are locked: unlock them to change the analysis »).

### Données et résultats dans le même dossier

**Regrouper les résultats avec leur table** (menu contextuel), ou la préférence **Afficher les tables avec leurs résultats dans le navigateur**, réunit les deux premières sections en une seule, « Tables et Résultats » : chaque table y est suivie, en retrait, des feuilles de résultats qui l'analysent, et la section **Résultats** disparaît. La commande est cochée (✔) quand ce mode est actif ; elle bascule d'un mode à l'autre.

## La zone des feuilles et le zoom

La zone centrale affiche la feuille active. Les tables, les résultats et les notes s'affichent sur fond blanc ; les graphes et les planches sont posés sur un fond gris : un graphe apparaît sur une feuille de papier, comme il sera imprimé, et une planche est sa propre page.

Une ligne d'outils surmonte chaque feuille :

- table : le type de table (« Table XY (3 réplicats) »…), puis **Formater la table…**, **Analyser…** et **Graphe** ;
- résultats : le nom de l'analyse, puis **Paramètres…**, **Relancer la simulation** (simulations seulement), **Copier**, **Copier les méthodes**, **Exporter…**, **Vérifier dans R…** et **Vérifier dans Python…** ;
- graphe : **Formater le graphe…**, **Exporter…** et un rappel : « Clic pour sélectionner · glisser pour déplacer · poignées pour redimensionner · double-clic pour modifier · clic droit pour plus d’options » (ou la consigne de l'outil de dessin actif) ;
- planche : **Disposer les graphes…** et **Exporter…** ;
- notes : « Notes », la liste **Documents** et **Importer du texte…**.

### Le zoom

Le zoom agrandit ou réduit l'affichage des graphes et des planches (il ne change ni leur taille réelle ni les fichiers exportés) :

- **Affichage › Zoom › Zoom avant** (Ctrl+= ou Ctrl++) et **Zoom arrière** (Ctrl+-) : par paliers de 25 %, entre 10 % et 1000 % ;
- **Affichage › Zoom › Taille réelle (100 %)** (Ctrl+0) et les valeurs fixes de 10 % à 1000 % ;
- **Affichage › Zoom › Ajuster à la page** : la page entière tient dans la zone centrale ;
- Ctrl + molette de la souris, le pointeur sur la page : zoom progressif ;
- le curseur de la barre d'état (de 10 % à 400 %) et ses deux boutons ; le pourcentage s'affiche à droite.

Le zoom est commun à tous les graphes et à toutes les planches et n'est pas enregistré avec le projet. Il ne s'applique pas aux tables : pour agrandir le texte d'une table, utilisez **Format › Agrandir le texte** (Ctrl+Maj+.) ou la taille de police des tables dans les préférences.

**Affichage › Règles** ajoute des règles graduées autour de la page d'un graphe ou d'une planche, et **Affichage › Grille** une grille d'alignement, en centimètres ou en pouces selon **Préférences › Affichage › Unités**.

## L'Inspecteur

L'Inspecteur est un panneau de propriétés, à droite, qui montre et modifie la feuille active et l'élément sélectionné. Il est masqué par défaut : les éléments se modifient aussi par double-clic et par les fenêtres de mise en forme.

Pour l'afficher : cliquez le bouton de l'Inspecteur à l'extrémité droite de la barre de menus (info-bulle « Afficher ou masquer l’Inspecteur »), ou choisissez **Affichage › Inspecteur**. Pour le masquer : la croix ✕ en haut du panneau, ou les mêmes commandes. Variance retient votre choix pour les sessions suivantes.

Son contenu dépend de la feuille active (son type est rappelé en haut, à droite du titre « Inspecteur ») :

- **table** : les réglages de **Type et format de table** (type de table, format des X et des Y, réplicats, nombre de lignes, titre de X, liste des jeux de données avec leur titre, leur type de variable pour les tables Variables multiples, un bouton ✖ pour les supprimer et **+ Ajouter un jeu**), puis les boutons **Analyser…** et **Nouveau graphe** ;
- **résultats** : le nom et la famille de l'analyse, le lien « Table d’entrée : » vers la table analysée (un clic l'ouvre), les jeux de données analysés (« tous » ou leurs lettres), **⚙ Paramètres d’analyse… (Ctrl+Maj+A)**, la case **Verrouiller les résultats (sans recalcul)**, la liste des tables de sortie avec un bouton pour faire le graphe de chacune (« Représenter cette table »), et le nombre de comparaisons utilisables pour annoter les graphes ;
- **graphe** : des rubriques repliables, **Objet sélectionné** (si un objet est sélectionné), **Graphe** (type, titre, palette, taille…), **Axe X**, **Axe Y**, **Second axe Y** (s'il sert), une rubrique au nom du type pour les graphes qui ont leurs propres réglages (**Carte de chaleur**, **Diagramme circulaire**, **Graphe à bulles**…), **Jeux de données**, **Format des points individuels**, **Courbes ajustées** et **Annotations issues des analyses** ; un clic sur un élément du graphe ouvre la rubrique correspondante ;
- **planche** : **Objet sélectionné**, **Page** et **Graphes sur la page** ;
- **notes** : « Feuille de notes » et la liste **Liée à** (« Tout le projet » ou une table).

Sans feuille active, l'Inspecteur affiche « Aucune feuille sélectionnée. ». Chaque modification s'applique aussitôt et s'annule par Ctrl+Z.

## La barre d'état

La barre d'état, en bas de la fenêtre (**Affichage › Barre d’état** l'affiche ou la masque), contient de gauche à droite :

1. deux flèches, **Feuille précédente (Ctrl+Page préc.)** et **Feuille suivante (Ctrl+Page suiv.)** : elles parcourent toutes les feuilles dans l'ordre du navigateur, section après section, et reviennent au début après la dernière ;
2. cinq boutons de section (tables, notes, résultats, graphes, planches) : un clic va à la première feuille de la section (« Aller à la section … ») ; le bouton de la section active est surligné, celui d'une section vide est estompé ;
3. le choix de la feuille : une liste déroulante des feuilles de la section active, pour passer directement de l'une à l'autre ;
4. les feuilles liées : un bouton qui ouvre la liste des feuilles liées à la feuille active (« Aller à une feuille liée (données, analyses, graphes, planches) ») ; il est grisé s'il n'y en a aucune ;
5. l'icône et le nom de la feuille active, précédés de sa section ;
6. pour une table, la position du curseur et le nombre de lignes utilisées, par exemple « Ligne 3 · A2 · 11 lignes utilisées » ;
7. des badges d'état : **LIÉE** (table liée à un fichier), **VERROUILLÉE** (feuille verrouillée), **ORPHELINE** (résultats dont la table a été supprimée), et une icône de trombone si des fichiers sont joints à la feuille (un clic ouvre la fenêtre des fichiers joints) ;
8. le dernier message de Variance (« Prêt », « Enregistré », « Sauvegarde automatique enregistrée : … », messages d'erreur…) ;
9. à droite, le zoom des graphes et des planches : bouton de réduction (Ctrl+-), curseur, bouton d'agrandissement (Ctrl+=) et pourcentage ; ils sont grisés sur les autres feuilles.

> **Conseil** : avec **Préférences › Services › Journal de diagnostic étendu**, chaque message de la barre d'état est aussi écrit, avec son heure, dans le fichier variance.log du dossier de configuration (bouton **Ouvrir le dossier des journaux** des préférences).

## Les notes autocollantes

Une note autocollante est un pense-bête collé sur une feuille : ce qu'il reste à vérifier, une précaution, une idée. Elle est enregistrée avec le projet mais n'apparaît ni à l'impression ni à l'export.

1. Affichez la feuille, puis **Objets › Note autocollante** et une couleur (**Jaune**, **Rouge**, **Bleu**, **Vert**, **Violet**, **Orange**) ; **Note autocollante** du menu contextuel du navigateur et du bouton de nouvelle feuille du ruban créent une note jaune.
2. La note apparaît au-dessus de la feuille, avec le champ « Saisissez une note… » : tapez le texte.
3. Faites-la glisser par son en-tête « Note » pour la déplacer (elle reste dans la zone centrale).

Les trois boutons de l'en-tête : ● change la couleur (Jaune, Rouge, Bleu, Vert, Violet, Orange, Gris) ; – réduit la note à sa première ligne, en italique (« (vide) » si elle est vide), et ▢ la rouvre ; ✖ la supprime. Dans le navigateur, une icône de note signale les feuilles qui en portent, et l'info-bulle donne leur nombre. Les modifications d'une note s'annulent comme les autres ; des frappes rapprochées forment une seule étape.

## Les raccourcis clavier

Voici la liste complète des raccourcis de Variance. **Aide › Raccourcis clavier** en affiche l'essentiel dans une fenêtre. Ctrl désigne la touche Ctrl (Cmd sur macOS) ; Maj la touche Majuscule.

Les raccourcis d'édition (annuler, couper, copier, coller, tout sélectionner, exclure…) ne s'appliquent pas pendant la frappe dans un champ de texte (cellule en cours de modification, champ d'une fenêtre, note) : là, Ctrl+Z, Ctrl+C, Ctrl+V, Ctrl+A agissent sur le texte.

### Fichiers

| Raccourci | Action |
|---|---|
| Ctrl+N | nouveau projet (fenêtre Démarrer) |
| Ctrl+O | ouvrir un projet |
| Ctrl+S | enregistrer |
| Ctrl+Maj+S | enregistrer sous |
| Ctrl+W ou Ctrl+F4 | fermer le projet |
| Ctrl+P | imprimer |
| Ctrl+Maj+E | exporter la feuille |
| Ctrl+Maj+P | exporter vers PowerPoint |
| Ctrl+Maj+W | exporter vers Word |
| Ctrl+Q | quitter Variance |

### Édition

| Raccourci | Action |
|---|---|
| Ctrl+Z ou Alt+Retour arrière | annuler |
| Ctrl+Y ou Ctrl+Maj+Z | rétablir |
| Ctrl+X ou Maj+Suppr | couper |
| Ctrl+C ou Ctrl+Inser | copier |
| Ctrl+V ou Maj+Inser | coller |
| Ctrl+Maj+T | coller en transposant |
| Ctrl+Maj+V | collage spécial (tables) |
| Ctrl+A | tout sélectionner |
| Ctrl+Maj+D | exclure ou réintégrer les valeurs sélectionnées |
| Ctrl+F | rechercher dans le projet |
| F2 | renommer la feuille (hors des tables, où F2 modifie la cellule) |

### Navigation et analyses

| Raccourci | Action |
|---|---|
| Ctrl+K | ouvrir la palette de commandes (recherche floue de feuilles, commandes, analyses, thème et langue) |
| Ctrl+PgPréc / Ctrl+PgSuiv | feuille précédente / suivante |
| Alt+1 | aller à la section Tables |
| Alt+2 | aller à la section Notes |
| Alt+3 | aller à la section Résultats |
| Alt+4 | aller à la section Graphes |
| Alt+5 | aller à la section Planches |
| Ctrl+1, Ctrl+2, Ctrl+3 | premier, deuxième, troisième onglet d'une feuille de résultats |
| Ctrl+Tab / Ctrl+Maj+Tab | onglet de résultats suivant / précédent |
| Ctrl+Maj+A | réglages de l'analyse |
| F9 | recalculer toutes les analyses |
| Maj+F9 | nouvelle simulation (analyses de la famille Simuler) |
| F1 | guide de l'utilisateur |

### Tables de données

| Raccourci | Action |
|---|---|
| frappe d'un caractère | remplace le contenu de la cellule active |
| Entrée / Maj+Entrée | valide et descend / monte |
| Tab / Maj+Tab | valide et va à droite / à gauche |
| flèches | déplacent le curseur (et valident une valeur tapée) ; avec Maj, étendent la sélection |
| Ctrl+flèches | vont à la première ligne, à la dernière ligne utilisée, à la première ou à la dernière colonne |
| Origine / Fin | début / fin de la ligne |
| Ctrl+Origine / Ctrl+Fin | première cellule / dernière cellule utilisée |
| PgPréc / PgSuiv | un écran plus haut / plus bas |
| F2 ou double-clic | modifie la cellule sans l'effacer |
| Échap | annule la modification en cours ; sinon réduit la sélection à la cellule active |
| Suppr ou Retour arrière | efface les cellules sélectionnées |
| Ctrl+Espace / Maj+Espace | sélectionne la colonne / la ligne |
| Ctrl+Maj+. / Ctrl+Maj+, | texte des tables plus grand / plus petit |

### Graphes et planches

| Raccourci | Action |
|---|---|
| clic, Maj+clic, glisser | sélectionner, ajouter à la sélection, déplacer |
| double-clic | modifier un texte ou un titre sur place ; mettre en forme un axe, un jeu de données, la légende ou un objet |
| flèches / Maj+flèches | déplacer la sélection d'un point / de dix points |
| Suppr ou Retour arrière | supprimer les objets sélectionnés (masquer le titre ou la légende sélectionnés) |
| Échap | quitter l'outil de dessin, vider la sélection |
| Ctrl+D | dupliquer les objets sélectionnés |
| Ctrl+G / Ctrl+Maj+G | grouper / dégrouper |
| Ctrl+B, Ctrl+I, Ctrl+U | gras, italique, souligné des textes sélectionnés |
| Ctrl+Maj+. / Ctrl+Maj+, | texte plus grand / plus petit (objets sélectionnés, élément sélectionné, ou tous les textes du graphe) |
| Ctrl+= ou Ctrl++ / Ctrl+- | zoom avant / arrière |
| Ctrl+0 | zoom à 100 % |
| Ctrl+molette | zoom progressif |

### Notes

| Raccourci | Action |
|---|---|
| Ctrl+B, Ctrl+I, Ctrl+U | gras, italique, souligné du texte sélectionné des notes |
| Ctrl+Maj+= / Ctrl+= | exposant / indice |
| Ctrl+Maj+. / Ctrl+Maj+, | notes plus grandes / plus petites |

Dans le champ de texte d'un objet (Inspecteur ou fenêtre **Formater l’objet**), Ctrl+Maj+= met la sélection en exposant et Ctrl+= en indice.

## Les préférences

**Outils › Préférences…** ouvre la fenêtre **Préférences**. Ses réglages sont rangés en rubriques repliables : **Affichage** et **Enregistrement et impression** sont ouvertes, les autres se déplient d'un clic. En bas : **OK** applique et enregistre les préférences, **Annuler** abandonne les changements, **Rétablir par défaut** remet toutes les valeurs par défaut dans la fenêtre (la liste des fichiers récents est conservée ; cliquez ensuite **OK** pour les appliquer). Les préférences sont propres à votre compte : elles sont enregistrées dans le fichier preferences.json du dossier de configuration (%APPDATA%\Variance sous Windows), pas dans les projets.

### Affichage

| Réglage | Effet | Défaut |
|---|---|---|
| **Langue** | Système (auto), English ou Français ; aussi **Affichage › Langue** (**View › Language**) et la palette de commandes | Système (auto) |
| **Thème** | Selon le système, Clair ou Sombre ; aussi **Affichage › Thème** et le bouton lune/soleil | Clair |
| **Unités** | Centimètres ou Pouces : règles, grille, taille des pages et des graphes | Centimètres |
| **Lire 1-2-2030 comme** | **1 février** (jour d'abord) ou **2 janvier** (mois d'abord) : lecture des dates ambiguës | 1 février |
| **Taille de police des tables** | taille du texte des tables (8 à 24 points) | 13 |
| **Utiliser un vrai signe moins (−) plutôt qu’un trait d’union** | vrai signe moins dans les graphes | cochée |
| **Afficher les info-bulles** | affiche les info-bulles | cochée |
| **Complétion automatique des titres** | complète les libellés de lignes des tables à partir de ceux déjà saisis | cochée |
| **Afficher les tables avec leurs résultats dans le navigateur** | section « Tables et Résultats » | décochée |

### Enregistrement et impression

| Réglage | Effet | Défaut |
|---|---|---|
| **Sauvegarde automatique toutes les (minutes, 0 = jamais)** | intervalle de la sauvegarde automatique (0 à 120) | 5 |
| **Sauvegarder aussi en changeant de feuille** | sauvegarde aussi à chaque changement de feuille | décochée |
| **Proposer la récupération au démarrage** | fenêtre **Récupérer un travail non enregistré** au démarrage | cochée |
| **Séparateur décimal (copie et export)** | point ou virgule décimale dans le texte copié (tables, résultats) et dans l'export des tables en CSV ou en texte (`Système`, `Point (.)` ou `Virgule (,)`) | Système |

### Graphes par défaut

| Réglage | Effet | Défaut |
|---|---|---|
| **Palette par défaut** | palette des nouveaux graphes | Standard |
| **Zone de tracé (pt)** | largeur et hauteur de la zone de tracé des nouveaux graphes (40 à 1000 points) | 260 × 200 |
| **Police** | police des graphes créés par les commandes « Nouveau graphe » | Arial |
| **Barres d’erreur** | barres d'erreur proposées par la fenêtre **Nouveau graphe** : ET, ESM, IC à 95 %, Étendue, Écart interquartile ou Aucun | ET |
| **Nuages de points** | disposition des nuages de points (« Standard (selon la densité) », « Classique » ou « Étalé (aléatoire) ») des graphes créés par les commandes « Nouveau graphe » | Standard |
| **Taille des symboles**, **Épaisseur des traits** | taille des symboles (1 à 30) et épaisseur des lignes (0,25 à 10) des graphes créés par les commandes « Nouveau graphe » | 6 et 1 |

La palette et la taille de la zone de tracé s'appliquent à tous les nouveaux graphes, y compris celui que crée la fenêtre Démarrer ; la police, la disposition des nuages, la taille des symboles et l'épaisseur des lignes s'appliquent aux graphes créés ensuite par **Feuille › Nouveau graphe…** et les autres commandes de création de graphe.

### Analyse

| Réglage | Effet | Défaut |
|---|---|---|
| **Chiffres significatifs** | chiffres significatifs des nouvelles analyses (1 à 15) | 4 |
| **Format des valeurs p** | Standard, Détaillé, APA ou NEJM : présentation des P des nouvelles analyses | Standard |

Ces deux réglages donnent les valeurs initiales de **Chiffres significatifs** et **Format des valeurs p** dans les paramètres de chaque nouvelle analyse ; une analyse existante se règle par **Format › Décimales…**.

### Feuille de notes

- **Créer une feuille de notes avec chaque nouvelle table** : chaque nouvelle table (créée ou importée) reçoit des notes rattachées, nommées « Notes – » suivi du nom de la table (décochée par défaut).
- **Constantes par défaut :** la liste des constantes des nouvelles notes, avec leur nom et leur valeur ; ✖ en retire une, **+ Ajouter une constante** en ajoute une. Par défaut : Study, Date, Investigator, Method, Lab notebook.

### Dossiers

Quatre dossiers proposés par les fenêtres de fichiers : **Projets** (ouvrir, enregistrer, importer), **Exports** (exports et PDF), **Scripts** et **Modèles et exemples** (dossier des exemples de la fenêtre Démarrer). Tapez un chemin ou choisissez un dossier avec le bouton … ; laissé vide (« (dernier utilisé) »), c'est le système qui choisit, en général le dernier dossier utilisé.

### Services

- **Journal de diagnostic étendu** : écrit chaque message de la barre d'état dans le fichier variance.log ;
- **Ouvrir le dossier des journaux** : ouvre le dossier de configuration de Variance ;
- **Réafficher les alertes masquées** : réaffiche les alertes masquées (comme **Affichage › Réafficher les alertes masquées**).

## Erreurs fréquentes et conseils

- **« Le menu Format n'a pas la commande que je cherche ».** Son contenu dépend de la feuille active : affichez d'abord la table, le graphe ou la planche en question.
- **« Une commande est grisée ».** Elle ne s'applique pas à la feuille active (une analyse sur un type de table qui ne lui convient pas, une commande d'objets sans objet sélectionné). L'info-bulle d'un bouton grisé reste lisible.
- **« L'Inspecteur a disparu ».** Il est masqué par défaut ; affichez-le avec le bouton à droite de la barre de menus ou **Affichage › Inspecteur**.
- **« Ctrl+Z n'annule pas ma dernière opération ».** Un champ de texte a le clavier : validez ou quittez-le d'abord.
- **« F2 ne renomme pas la feuille ».** Dans une table, F2 modifie la cellule ; renommez par double-clic dans le navigateur ou **Feuille › Renommer…**.
- **Retrouver une feuille ou une commande dans un grand projet** : appuyez sur **Ctrl+K** (palette de commandes), ou utilisez le champ **Rechercher…** du navigateur, **Édition › Rechercher…** (Ctrl+F), la liste de la barre d'état ou le volet **Feuilles liées**.
- **Comparer deux feuilles** : **Affichage › Vue scindée › Deux feuilles côte à côte** ou **Deux feuilles superposées**.

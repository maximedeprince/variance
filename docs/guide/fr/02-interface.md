# L'interface

Ce chapitre fait le tour de la fenêtre principale de Variance : la barre de menus et le contenu de chaque menu, le ruban et ses groupes, le navigateur, la zone des feuilles et le zoom, l'Inspector, la barre d'état, les notes autocollantes, la liste complète des raccourcis clavier et la fenêtre des préférences.

## Vue d'ensemble de la fenêtre

De haut en bas et de gauche à droite :

- la **barre de menus** (File, Edit, View, Sheet, Analysis, Format, Objects, Tools, Help), avec quatre boutons à son extrémité droite : aide (F1), thème clair ou sombre, affichage de l'Inspector et galerie ;
- le **ruban**, une barre d'outils en huit groupes nommés (Project, Edit, Sheets, Analyses, Format, Annotate, Font, Output) ;
- le **navigateur**, panneau de gauche, qui liste les feuilles du projet par section ;
- la **zone des feuilles**, au centre, qui affiche la feuille active (table, notes, résultats, graphe ou layout) ;
- l'**Inspector**, panneau de droite, masqué par défaut, qui montre les propriétés de la feuille active et de la sélection ;
- la **barre d'état**, en bas, avec la navigation entre feuilles, la position du curseur, les messages et le zoom.

Le navigateur et l'Inspector se redimensionnent en faisant glisser leur bord. **View › Ribbon**, **View › Navigator**, **View › Inspector** et **View › Status Bar** affichent ou masquent le ruban, les deux panneaux et la barre d'état. Une coche (✔) devant ces commandes indique qu'ils sont affichés.

Toutes les commandes passent par le même mécanisme : un élément de menu, un bouton du ruban, un raccourci clavier ou un élément de menu contextuel portant le même nom font exactement la même chose. Les commandes qui ne s'appliquent pas à la feuille active sont grisées.

Les fenêtres de dialogue s'ouvrent au milieu de la fenêtre principale ; une seule est ouverte à la fois (en ouvrir une autre remplace la précédente). La plupart se ferment par **OK**, **Cancel**, **Close** ou leur case de fermeture ; certaines, comme **Table Type and Format**, appliquent chaque modification aussitôt.

## La barre de menus

Les menus sont toujours les mêmes, sauf **Format**, dont le contenu suit le type de la feuille active.

### File

| Commande | Raccourci | Rôle |
|---|---|---|
| **New Project** | Ctrl+N | remplace le projet par un projet vide et ouvre la fenêtre Start |
| **New Table…** | | fenêtre Start : ajoute une table (et son graphe) au projet ouvert |
| **Open…** | Ctrl+O | ouvre un projet (.var), un modèle (.vart), un fichier d’échange XML (.xml, .pzfx) ou les tables de données d’un fichier Prism (.prism) |
| **Recent Files** | | les dix derniers fichiers |
| **Add Sheets from a File…** | | ajoute au projet ouvert les feuilles d'un autre projet ou d'un fichier d'échange |
| **Save** | Ctrl+S | enregistre le projet |
| **Save As…** | Ctrl+Maj+S | enregistre sous un autre nom |
| **Save Other** | | **Copy of the Project…**, **As a Template…**, **As an Example…**, **Linked Sheets as a Project…**, **Linked Sheets as a Method…**, **Rename File…** |
| **Import Data…** | | importe un fichier texte ou un classeur |
| **Export › This Sheet…** | Ctrl+Maj+E | exporte la feuille : graphes et layouts en PDF, SVG, EPS, EMF, WMF, PNG, TIFF, JPEG, BMP ou PCX ; tables et résultats en CSV, texte, XML ou HTML ; notes en texte, PDF ou Word |
| **Export › All Graphs…**, **All Layouts…** | | exporte tous les graphes (ou tous les layouts) en fichiers PDF, dans un dossier |
| **Export › To PowerPoint**, **To Word** | Ctrl+Maj+P, Ctrl+Maj+W | crée une présentation .pptx ou un document .docx avec la feuille active |
| **Email** | | **Project**, **Linked Sheets** ou **Current Sheet** : prépare un message électronique |
| **Print…** | Ctrl+P | fenêtre **Print** : quoi imprimer, imprimante ou fichier PDF |
| **Print to PDF…** | | la même fenêtre, réglée sur un fichier PDF |
| **Printer…** | | réglages de l'imprimante du système |
| **Close** | Ctrl+W | ferme le projet (Ctrl+F4 aussi) |
| **Close All** | | ferme le projet (un seul projet est ouvert à la fois) |
| **Quit** | Ctrl+Q | quitte Variance |

L'enregistrement, l'ouverture et les modèles sont décrits au chapitre « Premiers pas » ; l'import, l'export, l'impression et les documents Office au chapitre « Import, export, impression ».

### Edit

| Commande | Raccourci | Rôle |
|---|---|---|
| **Undo** (suivi du nom de l'opération) | Ctrl+Z | annule la dernière opération |
| **Redo** (suivi du nom de l'opération) | Ctrl+Y | rétablit l'opération annulée |
| **Cut**, **Copy**, **Paste** | Ctrl+X, Ctrl+C, Ctrl+V | presse-papiers : cellules d'une table, objets d'un graphe ou d'un layout, texte des notes ; **Copy** copie aussi l'onglet affiché d'une feuille de résultats |
| **Paste Transposed** | | colle en échangeant lignes et colonnes (tables, constantes des notes) |
| **Paste Special…** | Ctrl+Maj+V | colle dans une table avec des options (séparateur, titres, lignes à ignorer…) |
| **Select › All**, **Column**, **Row** | Ctrl+A, Ctrl+Espace, Maj+Espace | sélection dans une table (**All** sélectionne aussi tous les objets d'un graphe ou d'un layout) |
| **Find…** | Ctrl+F | cherche un texte ou une valeur dans tout le projet |
| **Exclude or Include Values** | Ctrl+Maj+D | exclut ou réintègre les valeurs sélectionnées (tables, tables de sortie des résultats) |
| **Clear** | Suppr | efface la sélection |
| **Rows and Columns** | | **Insert Rows or Columns…**, **Delete Rows or Columns…**, **Fill with a Series…** (suite arithmétique ou géométrique), **Sort by X**, **Sort by Row Label**, **Reverse Rows**, **Column Names…** (titres de la colonne X, des séries et des sous-colonnes), **Add a Subcolumn**, **Remove Data Set** |

La fenêtre **Find** cherche dans les noms des feuilles, les titres des séries et des lignes, les valeurs des cellules, les notes, les textes des graphes et les résultats. Tapez le texte, puis **Find** ou Entrée ; « N result(s) » donne le nombre de résultats, chacun étant un lien. Un clic ouvre la feuille ; pour une cellule de table, le curseur s'y place.

### View

| Commande | Raccourci | Rôle |
|---|---|---|
| **Theme › Light**, **Dark**, **Same as System** | | thème clair, thème sombre, ou celui du système |
| **Language › System (auto)**, **English**, **Français** | | change la langue de l'interface à chaud sans redémarrer |
| **Zoom › Zoom In**, **Zoom Out** | Ctrl+= (ou Ctrl++), Ctrl+- | zoom par pas de 25 % |
| **Zoom › Actual Size (100%)** | Ctrl+0 | zoom 100 % |
| **Zoom › Fit Page** | | règle le zoom pour voir toute la page du graphe ou du layout |
| **Zoom › 10%** à **1000%** | | zoom fixe (10, 50, 75, 150, 200, 400, 600, 800 ou 1000 %) |
| **Single Sheet** / **Gallery** | | affichage de la feuille ou galerie de vignettes de la section |
| **Split View** | | **One Sheet**, **Two Sheets, One Above the Other**, **Two Sheets Side by Side** |
| **Ribbon**, **Navigator**, **Inspector**, **Status Bar** | | affichent ou masquent ces parties de la fenêtre |
| **Rulers**, **Grid** | | règles et grille d'alignement autour des graphes et des layouts |
| **Row Labels** | | affiche ou masque la colonne des étiquettes de lignes des tables |
| **Go To** | Alt+1 à Alt+5 | va à la première feuille de **Tables**, **Notes**, **Results**, **Graphs** ou **Layouts** ; **Previous Sheet** (Ctrl+PgPréc), **Next Sheet** (Ctrl+PgSuiv), puis la liste de toutes les feuilles |
| **Results Tab** | Ctrl+1 à Ctrl+3 pour les trois premiers | onglets de la feuille de résultats active |
| **Show Hidden Warnings Again** | | réaffiche les alertes que vous aviez choisi de ne plus voir |

En vue partagée, le premier volet montre la feuille active ; le second a sa propre liste « Choose a sheet » (toutes les feuilles du projet) et un bouton ✖ (« Back to a single sheet »). Seule la feuille active se modifie : le second volet sert à consulter, par exemple la table pendant que vous travaillez sur son graphe.

### Sheet

| Commande | Raccourci | Rôle |
|---|---|---|
| **New Table…** | | fenêtre Start : nouvelle table et son graphe |
| **New Table, No Graph…** | | la même fenêtre, avec **Also draw its graph** décoché |
| **New Notes** | | nouvelle feuille de notes (« Project notes ») |
| **New Analysis…** | | fenêtre **Choose an Analysis** |
| **New Graph…** | | fenêtre **New Graph** pour la table affichée (ou celle du graphe ou des résultats affichés) |
| **New Layout…** | | fenêtre **Arrange Graphs on a Layout** |
| **Duplicate Sheet** | | copie la feuille active |
| **Rename…** | F2 | renomme la feuille active |
| **Delete…** | | supprime la feuille active ou les feuilles sélectionnées, après confirmation |
| **Sort Sheets…** | | change l'ordre des feuilles d'une section |
| **Lock Sheet** | | verrouille ou déverrouille la feuille active (ni recalcul, ni modification) |
| **Color Tag** | | étiquette de couleur des feuilles sélectionnées dans le navigateur |
| **Links Between Sheets…** | | tables liées à un fichier : mise à jour, rupture du lien, import lié |
| **Linked Sheets** | | les commandes qui agissent sur les feuilles liées à la feuille active (ci-dessous) |

La fenêtre **Sort Sheets…** montre les feuilles d'une section (choisie par les onglets du haut) avec trois boutons par feuille : ⏶ (**Move up**), ⏷ (**Move down**) et ⏫ (**Move to top**).

Les feuilles liées sont une table, ses analyses, leurs graphes, les layouts qui les montrent et les notes rattachées à la table. Le sous-menu **Sheet › Linked Sheets** agit sur celles de la feuille active :

- **Gallery of Linked Sheets** : vignettes de toutes les feuilles liées ;
- **Duplicate Linked Sheets…** (copies nommées « Copy of … »), **Copy Linked Sheets with an Empty Table…** (les mêmes analyses et graphes, prêts pour de nouvelles données) et **Reuse the Analyses and Graphs of Another Table…** (les analyses et graphes d'une autre table, reconstruits sur la table active) ;
- **Color Tag for All** : une même étiquette de couleur pour toutes les feuilles liées ;
- **Save as a Project…** (nouveau projet .var) et **Save as a Method…** (modèle .vart de ces feuilles) ;
- **Print** (fenêtre **Print**, réglée sur les feuilles liées) et **Email** ;
- **Delete Linked Sheets…** : les supprime toutes après confirmation.

Un layout qui montre des graphes de plusieurs tables est lié à chacune d'elles, mais ne relie pas ces tables entre elles.

### Analysis

- **Choose an Analysis…** : la fenêtre de choix de l'analyse et des données (voir « Premiers pas »).
- **Recent** : les analyses lancées récemment (huit au plus), grisées si elles ne s'appliquent pas à la table active.
- Un sous-menu par famille, qui liste ses analyses : **Prepare Data**, **Describe and Explore**, **Curves and Regression**, **Compare Groups**, **Survival**, **Clusters**, **Simulate**. Choisir une analyse ouvre directement ses réglages pour la table active (la table affichée, celle du graphe affiché, ou la première table de sortie des résultats affichés). Les analyses qui ne conviennent pas au type de la table sont grisées.
- **Analysis Settings…** (Ctrl+Maj+A) : rouvre les réglages de l'analyse affichée, ou de l'analyse dont le graphe affiché montre la courbe ou les résultats.
- **Recalculate All** (F9) : recalcule toutes les analyses du projet.
- **Run Simulation Again** (Maj+F9) : tire de nouveaux nombres aléatoires pour une analyse de la famille Simulate.
- **Custom Equations…** : les équations que vous avez écrites pour la régression non linéaire.

Les 49 analyses, famille par famille :

| Famille | Analyses |
|---|---|
| Prepare Data | Transform ; Rescale X (Concentrations) ; Normalize ; Thin Out Rows ; Baseline Subtraction and Column Arithmetic ; Transpose Table ; Share of Total ; Outlier Detection ; Reshape Table ; Filter Rows and Compute Variables |
| Describe and Explore | Descriptive Statistics ; Per-Row Summary ; Correlation ; Frequency Distribution ; Normality Tests ; Observed vs. Expected Frequencies ; Curve Smoothing, Derivative and Integral ; Area Under Curve ; Principal Component Analysis (PCA) ; Multiple P Values (FDR) |
| Curves and Regression | Nonlinear Regression ; Standard Curve Interpolation ; Simple Linear Regression ; Simple Logistic Regression ; Smoothing Curve (Spline, LOWESS) ; Deming Regression ; Multiple Linear Regression ; Multiple Logistic Regression ; Cox Proportional Hazards Regression ; Function Curve |
| Compare Groups | Two-Group Comparisons ; One-Sample Tests ; One-Way ANOVA ; Two-Way ANOVA ; Three-Way ANOVA ; Row-by-Row t Tests ; Nested t Test ; Nested One-way ANOVA ; Contingency Table Tests ; McNemar's Test (Paired Proportions) ; Bland-Altman Agreement ; ROC Curve |
| Survival | Survival Curves (Kaplan-Meier) |
| Clusters | Hierarchical Clustering ; K-means Clustering |
| Simulate | Random XY Data ; Random Groups ; Random 2×2 Table ; Monte Carlo Simulation |

Le chapitre « Tables de données » indique quelles analyses conviennent à chaque type de table ; le tutoriel de statistiques décrit chacune d'elles.

### Format

Le menu Format regroupe la mise en forme de la feuille active ; son contenu dépend du type de feuille. Sans feuille active, il affiche « Select a sheet ».

Sur une **table de données** :

- **Table Type and Format…** : type de table, formats de X et de Y, réplicats, lignes, titres, séries ;
- **Number Format…** : nombre de décimales affichées ;
- **Column Width…** : largeur des colonnes de données ;
- **Point Style…** : couleur, symbole et taille de points (ou de barres) particuliers dans tous les graphes de ces valeurs ;
- **Cell Color** : couleur de fond des cellules sélectionnées (Yellow, Red, Blue, Green, Purple, Orange, Tan, Gray, None) ;
- **Larger Text** (Ctrl+Maj+.) et **Smaller Text** (Ctrl+Maj+,) : taille du texte des tables.

Sur une **feuille de résultats** : **Analysis Settings…** (Ctrl+Maj+A), **Analyzed Data…**, **Decimal Places…** (chiffres significatifs et format des valeurs P), **Point Style…** et **Cell Color** (couleur de la cellule de résultats sélectionnée).

Sur un **graphe** : **Graph Type…** (fenêtre **Graph Type**) et le sous-menu **Graph Type** (un sous-menu par type de table, par exemple « For XY tables ») ; **Plotted Data Sets…** (quelles séries sont tracées, et dans quel ordre) ; **Data Set Style…** (**Format Graph**) ; **Axes** (**Frame and Crossing…**, **X Axis…**, **Y Axis…**, **Second Y Axis…**, **Axis Titles…** : onglets de **Format Axes**) ; **Palette** (**Next Palette**, **Previous Palette**, vos palettes, puis les palettes intégrées) et **Edit Palettes…** ; **Background Color…**, **Plot Area Color…** ; **Match Graphs to an Example…** ; **Order and Orientation** (**Reverse Data Sets**, **Reverse Legend**, **Reverse Rows**, **Swap Rows and Columns**, **Horizontal / Vertical Bars**) ; **Value Labels on Bars**, **Y = X Line** ; **Graph Size** (**Smaller**, **Larger**, **Exact Size…**) ; **Analysis Settings…** (Ctrl+Maj+A) et **Run Simulation Again** (Maj+F9).

Sur un **layout** : **Graph Grid…**, **Page Size…**, **Portrait / Landscape** et **Background Color…**.

Sur des **notes** : **Attach to a Table…**, **Text Font…**, **Text Format…**, **Selected Text** (**Bold** Ctrl+B, **Italic** Ctrl+I, **Underline** Ctrl+U, **Superscript** Ctrl+Maj+=, **Subscript** Ctrl+=, **Fixed-Width Font**), **Larger Text**, **Smaller Text** et **Import Text…**.

Les commandes des graphes et des layouts sont détaillées aux chapitres « Graphes » et « Layouts, résultats et notes ».

### Objects

Ce menu place des objets sur un graphe ou un layout et les arrange (textes, formes, images, tables incorporées, graphes placés sur un layout) :

- **Insert** : **Text**, **Text Box**, **Line**, **Arrow**, **Labeled Line**, **Rectangle**, **Ellipse**, **Arc**, **Equation (LaTeX text)** ;
- **Picture…** (PNG, JPEG, GIF, BMP, TIFF, TGA, ICO, PCX), **Embedded Table…** (table de données ou de résultats, tenue à jour), **Value from Notes or Results…** (texte lié à une constante des notes ou à un résultat), **Add a Graph…** (sur un layout) ;
- **Special Character** : **Greek Letters…**, **Math Symbols…**, **Accented Letters…**, **Pictograms…**, **Any Unicode Character…** ;
- annotations issues des analyses : **Significance Brackets…**, **Compact Letter Display…**, **Number-at-Risk Table** ;
- **Sticky Note** (jaune, rouge, bleue, verte, violette ou orange) et **Attachments and Voice Memos…** (enregistrer un mémo vocal au micro, joindre un fichier) ;
- **Align** (**Left**, **Center**, **Right**, **Top**, **Middle**, **Bottom**) et **Distribute** (**Horizontally**, **Vertically**) ;
- sur un layout seulement : **Line Up X Axes**, **Line Up Y Axes** (aligne exactement les axes des graphes), **Center on the Page**, **Same Size for All Graphs** ;
- **Bring to Front**, **Send to Back**, **Group** (Ctrl+G), **Ungroup** (Ctrl+Maj+G), **Lock / Unlock**, **Duplicate** (Ctrl+D), **Delete** (Suppr), **Position and Size…** ;
- **Move by One Step** (**Left**, **Right**, **Up**, **Down**) : déplace d'un point ; au clavier, les flèches déplacent d'un point et Maj+flèches de dix points.

### Tools

- **Palette de commandes…** (Ctrl+K / Cmd+K) : recherche floue et exécution au clavier de toute feuille, commande ou analyse statistique ;
- **Calculators…** : calculs rapides sans table (**P value from a statistic**, **Critical values**, **Descriptive statistics**, **CI of a mean**, **CI of a proportion**, **t test from mean, SD, n**, **2×2 table (Fisher, RR, OR)**, **Power and sample size (t test, proportions)**) ;
- **Scripts** : **Script Editor…** et **Run a Script File…** (voir « Import, export, impression ») ;
- **Check the XML Export…** : liste ce qui serait perdu à l'export vers le format d'échange XML ;
- **Associate .var Files** : associe les fichiers .var et .vart à Variance ;
- **Preferences…** : préférences de Variance.

### Help

- **User Guide** (F1), **Statistics Tutorial**, **Fitting Curves**, **Tips** : les guides intégrés ;
- **Keyboard Shortcuts** : la fenêtre des raccourcis clavier ;
- **Open the Demo Project** : remplace le projet par le projet de démonstration ;
- **Citing Variance** : la citation, avec un bouton **Copy the citation** ;
- **Vérifier les mises à jour…** : vérification manuelle sur GitHub Releases (Variance ne se connecte jamais tout seul) ;
- **About Variance** : version, auteur, licence, nombre d'analyses et d'équations de la bibliothèque.

## Le ruban

Le ruban, sous la barre de menus, rassemble les commandes courantes en huit groupes nommés. Ses boutons sont des icônes (seul **Analyze** porte un texte) : survolez-les pour lire leur infobulle, qui donne leur rôle et, s'il existe, leur raccourci. Un petit chevron à droite d'un bouton indique qu'il ouvre un menu. Les boutons qui ne s'appliquent pas à la feuille active sont grisés. Si la fenêtre est trop étroite, le ruban défile horizontalement. **View › Ribbon** le masque.

| Groupe | Boutons, de gauche à droite |
|---|---|
| Project | nouveau (menu : **New Project** Ctrl+N, **New Table…**, **Open the Demonstration Project**) ; ouvrir (menu : **Open…** Ctrl+O et les huit derniers fichiers) ; enregistrer (Ctrl+S) ; enregistrer sous (menu : **Save As…** Ctrl+Maj+S, **Save a Copy…**, **Save as Template…**) ; importer des données d'un fichier texte ou d'un classeur |
| Edit | annuler (Ctrl+Z) et rétablir (Ctrl+Y), dont les infobulles nomment l'opération ; couper (Ctrl+X), copier (Ctrl+C), coller (Ctrl+V) ; options de collage (menu : **Paste Transposed**, **Paste Special…** Ctrl+Maj+V) |
| Sheets | nouvelle feuille (menu : **New Table…**, **New Graph of These Data**, **New Layout…**, **New Notes Sheet**, **Sticky Note**) ; dupliquer (menu : **Duplicate Sheet**, **Duplicate Linked Sheets…**, **Reuse the Analyses and Graphs of Another Table…**, **Copy Linked Sheets with an Empty Table…**) ; supprimer la ou les feuilles sélectionnées ; étiquette de couleur (menu de couleurs) ; verrouiller (« Lock the sheet: no recalculation, no editing » ; le bouton reste enfoncé tant que la feuille est verrouillée) ; fichiers et mémos vocaux joints à la feuille |
| Analyses | première rangée : six analyses directes (régression non linéaire, régression linéaire simple, test t, ANOVA à un facteur, survie de Kaplan-Meier, statistiques descriptives) ; seconde rangée : **Analyze** (fenêtre **Choose an Analysis**), réglages de l'analyse affichée (Ctrl+Maj+A), recalcul de toutes les analyses, nouvelle simulation (Maj+F9) |
| Format | type de graphe (menu des types adaptés à la table) ; mise en forme du graphe (**Format Graph**) ; palette (menu : **Previous Palette**, **Next Palette**, **Edit Palettes…**, liste des palettes) ; aligner des graphes sur un exemple ; tri des lignes (menu : **Sort by X**, **Sort by Row Label**, **Reverse Rows**) ; exclusion de valeurs (Ctrl+Maj+D) ; décimales affichées ; **Point Style** |
| Annotate | texte ; zone de texte ; ligne (menu : **Line**, **Arrow**, **Labeled Line**) ; forme (menu : **Rectangle**, **Ellipse**, **Arc**) ; disposition (menu : **Left**, **Center**, **Right**, **Top**, **Middle**, **Bottom**, **Distribute Horizontally**, **Distribute Vertically**, **Group**, **Ungroup**, **Lock / Unlock**, **Bring to Front**, **Send to Back**) ; image ; équation (texte avec commandes LaTeX : x^{2}, CO_{2}) ; valeur des notes ou d'un résultat, tenue à jour ; table incorporée, tenue à jour ; caractères spéciaux (menu : **Greek Letters…**, **Math Symbols…**, **Accented Letters…**, **Pictograms…**, **Any Unicode Character…**) ; annotations issues des analyses (menu : **Significance Brackets…**, **Compact Letter Display…**, **Number-at-Risk Table**) |
| Font | police (**Arial** sans-serif, **Times New Roman** / **Georgia** serif ou **Courier New** chasse fixe) ; taille (6 à 48 points) ; couleur du texte (menu de huit couleurs) ; plus grand (Ctrl+Maj+.) et plus petit (Ctrl+Maj+,) ; gras (Ctrl+B), italique (Ctrl+I), souligné (Ctrl+U) ; exposant (Ctrl+Maj+=) et indice (Ctrl+=), pour les notes ; alignement des textes (menu : **Left**, **Center**, **Right**) |
| Output | exporter la feuille (Ctrl+Maj+E) ; imprimer la feuille (Ctrl+P) ; imprimante et mise en page ; courriel (menu : **Send the Sheet (PDF) by E-mail…**, **Send the Project by E-mail…**) ; export vers PowerPoint (Ctrl+Maj+P) ; export vers Word (Ctrl+Maj+W) ; copier la feuille dans le presse-papiers (sous Windows, les graphes et layouts sont copiés à la fois en EMF vectoriel et en PNG 300 dpi ; les tables et résultats en texte séparé par des tabulations) |

Remarques :

- les outils de dessin (texte, zone de texte, ligne, forme) restent enfoncés pendant que vous tracez l'objet à la souris ; un second clic sur le même bouton, un clic droit ou Échap quittent l'outil ;
- le groupe Font agit sur les objets texte sélectionnés d'un graphe ou d'un layout, ou sur le texte des notes ; les familles sans-serif, serif et chasse fixe sont disponibles à l'écran et dans tous les exports ;
- les caractères spéciaux du groupe Annotate sont aussi disponibles dans les notes.

À l'extrémité droite de la barre de menus, quatre boutons complètent le ruban : l'aide (F1), le thème (une lune, « Switch to the dark theme », ou un soleil, « Switch to the light theme »), l'Inspector (« Show or hide the Inspector (properties of the selection) ») et la galerie (« Gallery of the sheets of this section »).

## Le navigateur

Le navigateur, à gauche, est le sommaire du projet. En haut, « Project » et le nom du fichier (une fois le projet enregistré) ; dessous, un champ de recherche ; puis les feuilles, rangées en cinq sections ; enfin, en bas, le volet des feuilles liées à la feuille active.

### Sections et feuilles

Les cinq sections sont, dans l'ordre : **Tables**, **Notes**, **Results**, **Graphs** et **Layouts**. L'en-tête d'une section montre un triangle, une icône, le titre, le nombre de feuilles et, à droite, le bouton » qui ouvre la galerie de la section. Un clic sur l'en-tête replie ou déplie la section.

Chaque feuille occupe une ligne : son icône (selon le type de feuille) et son nom, abrégé par « … » s'il est trop long. La feuille active est surlignée et marquée d'une barre de couleur à gauche. À droite de la ligne, de petites marques signalent l'étiquette de couleur (un point coloré), le verrouillage (marque de verrou ; le nom est alors en italique) et les notes autocollantes (icône de note). Le nom d'une feuille de résultats s'affiche en rouge si l'analyse n'a pas pu être calculée ou si sa table a été supprimée. L'info-bulle d'une ligne rappelle la section et le nom, le nombre de notes autocollantes et, le cas échéant, « The analysis could not be computed (see the results sheet) ».

Un clic sur une feuille l'affiche (et quitte la galerie si elle était affichée).

### Rechercher

Tapez quelques lettres dans le champ **Search…** : seules les feuilles dont le nom contient ce texte (sans tenir compte des majuscules) restent affichées, dans toutes les sections. Entrée ouvre la première feuille trouvée. Effacez le texte pour tout revoir.

### Les entrées « Add… »

Chaque section se termine par une entrée en italique, précédée d'un ⊕, qui crée une feuille de cette section : **Add a table…** (fenêtre Start), **Add notes…** (nouvelle feuille de notes), **Add an analysis…** (fenêtre **Choose an Analysis**), **Add a graph…** (fenêtre **New Graph**) et **Add a layout…** (fenêtre **Arrange Graphs on a Layout**). Elles sont masquées pendant une recherche.

### Galeries

Le bouton » d'un en-tête de section, **View › Gallery** ou le bouton de galerie à droite de la barre de menus remplacent la feuille par une galerie : une vignette par feuille de la section (le rendu réel pour les graphes et les layouts ; pour les autres feuilles, une icône et un résumé, par exemple « One factor table, 12 rows », « 3 tab(s) » ou « 6 constant(s) »). Le titre indique la section (« Gallery — Graphs »). Un clic sur une vignette ouvre la feuille ; **Back to sheet view** ou **View › Single Sheet** reviennent à l'affichage normal. La galerie des feuilles liées (« Linked sheets gallery ») s'ouvre par **Sheet › Linked Sheets › Gallery of Linked Sheets** ou par le bouton » du volet Linked sheets.

### Le volet Linked sheets

Quand d'autres feuilles sont liées à la feuille active, un volet **Linked sheets** apparaît sous les sections, séparé par un trait : il liste, dans l'ordre du projet, toutes les feuilles liées (la table, ses analyses, leurs graphes, les layouts qui les montrent, les notes rattachées). Un clic ouvre une feuille. Ce volet se replie comme une section et dispose de son propre bouton de galerie.

### Sélectionner plusieurs feuilles

- Ctrl+clic ajoute une feuille à la sélection, ou l'en retire ; la feuille active en fait toujours partie.
- Maj+clic sélectionne toutes les feuilles de la section entre la feuille active et la feuille cliquée.
- Un clic simple revient à une seule feuille.

Les commandes **Sheet › Delete…** (et le bouton de suppression du ruban), **Sheet › Color Tag** et **File › Print…** (choix « The N sheets selected in the navigator ») s'appliquent alors à toutes les feuilles sélectionnées, en une seule étape d'annulation.

### Glisser-déposer

- Faites glisser une feuille sur une autre feuille de la même section : un trait bleu montre où elle sera placée (avant ou après la ligne survolée) ; relâchez pour la déplacer. Pendant le glisser, le nom de la feuille suit le pointeur.
- Faites glisser un graphe du navigateur sur la page d'un layout affiché au centre : la page s'entoure d'un cadre bleu, et le graphe est placé à l'endroit où vous le relâchez (au plus la moitié de la largeur et de la hauteur de la page). Seuls les graphes peuvent être déposés sur un layout.

**Sheet › Sort Sheets…** permet aussi de réordonner les feuilles d'une section.

### Le menu contextuel

Un clic droit sur une feuille l'active (si elle ne faisait pas partie de la sélection, la sélection est remplacée) et ouvre ce menu :

- **Open Linked Sheet** : les feuilles liées (ses données, ses analyses, ses graphes, ses layouts) ;
- **Rename Sheet (F2)** ;
- **Color Tag** : Yellow, Red, Blue, Green, Purple, Orange, Gray, None ;
- **Lock / Unlock Sheet** ;
- **Export…**, **Print…** ;
- **Delete Sheets…**, **Sort Sheets…** ;
- **Duplicate Sheet**, **Duplicate Linked Sheets…**, **Reuse the Analyses and Graphs of Another Table…**, **Copy Linked Sheets with an Empty Table…** ;
- pour une table ou des résultats : **New Graph of These Data** et **New Analysis…** ;
- **Sticky Note**, **Attachments and Voice Memos…** ;
- **Expand All**, **Collapse All** : déplie ou replie toutes les sections ;
- **Group Results with Their Table** : voir plus bas.

### Renommer une feuille

Double-cliquez la feuille dans le navigateur, ou utilisez F2 (hors des tables, où F2 modifie la cellule), **Sheet › Rename…** ou le menu contextuel. Dans la fenêtre **Rename Sheet**, tapez le nom puis **OK** ou Entrée. Un nom ne peut pas être vide, et deux feuilles d'une même section ne peuvent pas porter le même nom (Variance refuse avec un message) : les noms désignent les feuilles dans les scripts, dans les textes reliés à des résultats et dans l'outil en ligne de commande.

### Étiquettes de couleur

Une étiquette de couleur (Yellow, Red, Blue, Green, Purple, Orange ou Gray ; None pour l'enlever) marque une feuille d'un point coloré dans le navigateur, par exemple pour repérer les feuilles à vérifier ou celles qui vont dans un article. Elle se choisit dans **Sheet › Color Tag**, le menu contextuel ou le bouton d'étiquette du groupe Sheets du ruban, pour toutes les feuilles sélectionnées ; **Sheet › Linked Sheets › Color Tag for All** étiquette toutes les feuilles liées.

### Verrouiller une feuille

Une feuille verrouillée ne peut plus être modifiée, et des résultats verrouillés ne sont plus recalculés : leurs valeurs restent celles du moment du verrouillage, même si les données changent. Verrouillez une feuille par **Sheet › Lock Sheet**, **Lock / Unlock Sheet** du menu contextuel ou le bouton de verrou du ruban ; la même commande la déverrouille. Une feuille verrouillée a son nom en italique et une marque de verrou dans le navigateur ; la barre d'état affiche « LOCKED » et une table verrouillée porte « LOCKED · READ-ONLY » au-dessus de sa grille. Toute tentative de modification est refusée avec un message (« this sheet is locked » ; pour des résultats, « these results are locked: unlock them to change the analysis »).

### Données et résultats dans le même dossier

**Group Results with Their Table** (menu contextuel), ou la préférence **Show data tables together with their results in the navigator**, réunit les deux premières sections en une seule, « Tables and Results » : chaque table y est suivie, en retrait, des feuilles de résultats qui l'analysent, et la section **Results** disparaît. La commande est cochée (✔) quand ce mode est actif ; elle bascule d'un mode à l'autre.

## La zone des feuilles et le zoom

La zone centrale affiche la feuille active. Les tables, les résultats et les notes s'affichent sur fond blanc ; les graphes et les layouts sont posés sur un fond gris : un graphe apparaît sur une feuille de papier, comme il sera imprimé, et un layout est sa propre page.

Une ligne d'outils surmonte chaque feuille :

- table : le type de table (« XY table (3 replicate(s)) »…), puis **Format Table…**, **Analyze…** et **Graph** ;
- résultats : le nom de l'analyse, puis **Settings…**, **Run Simulation Again** (simulations seulement), **Copy** et **Export…** ;
- graphe : **Format Graph…**, **Export…** et un rappel : « Click to select · drag to move · handles resize · double-click to edit · right-click for more » (ou la consigne de l'outil de dessin actif) ;
- layout : **Arrange Graphs…** et **Export…** ;
- notes : « Notes », la liste **Documents:** et **Import Text…**.

### Le zoom

Le zoom agrandit ou réduit l'affichage des graphes et des layouts (il ne change ni leur taille réelle ni les fichiers exportés) :

- **View › Zoom › Zoom In** (Ctrl+= ou Ctrl++) et **Zoom Out** (Ctrl+-) : par paliers de 25 %, entre 10 % et 1000 % ;
- **View › Zoom › Actual Size (100%)** (Ctrl+0) et les valeurs fixes de 10 % à 1000 % ;
- **View › Zoom › Fit Page** : la page entière tient dans la zone centrale ;
- Ctrl + molette de la souris, le pointeur sur la page : zoom progressif ;
- le curseur de la barre d'état (de 10 % à 400 %) et ses deux boutons ; le pourcentage s'affiche à droite.

Le zoom est commun à tous les graphes et layouts et n'est pas enregistré avec le projet. Il ne s'applique pas aux tables : pour agrandir le texte d'une table, utilisez **Format › Larger Text** (Ctrl+Maj+.) ou la taille de police des tables dans les préférences.

**View › Rulers** ajoute des règles graduées autour de la page d'un graphe ou d'un layout, et **View › Grid** une grille d'alignement, en centimètres ou en pouces selon **Preferences › View › Units**.

## L'Inspector

L'Inspector est un panneau de propriétés, à droite, qui montre et modifie la feuille active et l'élément sélectionné. Il est masqué par défaut : les éléments se modifient aussi par double-clic et par les fenêtres de mise en forme.

Pour l'afficher : cliquez le bouton de l'Inspector à l'extrémité droite de la barre de menus (info-bulle « Show or hide the Inspector (properties of the selection) »), ou choisissez **View › Inspector**. Pour le masquer : la croix ✕ en haut du panneau, ou les mêmes commandes. Variance retient votre choix pour les sessions suivantes.

Son contenu dépend de la feuille active (son type est rappelé en haut, à droite du titre « Inspector ») :

- **table** : les réglages de **Table Type and Format** (type de table, format des X et des Y, réplicats, nombre de lignes, titre de X, liste des jeux de données avec leur titre, leur type de variable pour les tables Multivariable, un bouton ✖ pour les supprimer et **+ Add data set**), puis les boutons **Analyze…** et **New Graph** ;
- **résultats** : le nom et la famille de l'analyse, le lien « Input table: » vers la table analysée (un clic l'ouvre), les jeux de données analysés (« all » ou leurs lettres), **⚙ Analysis settings… (Ctrl+Maj+A)**, la case **Lock the results (no recalculation)**, la liste des tables de sortie avec un bouton pour faire le graphe de chacune (« Graph this table »), et le nombre de comparaisons utilisables pour annoter les graphes ;
- **graphe** : des rubriques repliables, **Selected object** (si un objet est sélectionné), **Graph** (type, titre, palette, taille…), **X axis**, **Y axis**, **Second Y axis** (s'il sert), des rubriques propres à certains types (**Heat map**, **Pie**, **Bubble plot**), **Data sets**, **Format of individual points**, **Fitted curves** et **Annotations from analyses** ; un clic sur un élément du graphe ouvre la rubrique correspondante ;
- **layout** : **Selected object**, **Page** et **Graphs on the page** ;
- **notes** : « Notes sheet » et la liste **Linked to:** (« Whole project » ou une table).

Sans feuille active, l'Inspector affiche « No sheet selected. ». Chaque modification s'applique aussitôt et s'annule par Ctrl+Z.

## La barre d'état

La barre d'état, en bas de la fenêtre (**View › Status Bar** l'affiche ou la masque), contient de gauche à droite :

1. deux flèches, **Previous sheet (Ctrl+PgPréc)** et **Next sheet (Ctrl+PgSuiv)** : elles parcourent toutes les feuilles dans l'ordre du navigateur, section après section, et reviennent au début après la dernière ;
2. cinq boutons de section (tables, notes, résultats, graphes, layouts) : un clic va à la première feuille de la section (« Go to the … section ») ; le bouton de la section active est surligné, celui d'une section vide est estompé ;
3. le choix de la feuille : une liste déroulante des feuilles de la section active, pour passer directement de l'une à l'autre ;
4. les feuilles liées : un bouton qui ouvre la liste des feuilles liées à la feuille active (« Go to a linked sheet (its data, analyses, graphs, layouts) ») ; il est grisé s'il n'y en a aucune ;
5. l'icône et le nom de la feuille active, précédés de sa section ;
6. pour une table, la position du curseur et le nombre de lignes utilisées, par exemple « Row 3 · A2 · 11 rows used » ;
7. des badges d'état : **LINKED** (table liée à un fichier), **LOCKED** (feuille verrouillée), **ORPHANED** (résultats dont la table a été supprimée), et une icône de trombone si des fichiers sont joints à la feuille (un clic ouvre la fenêtre des fichiers joints) ;
8. le dernier message de Variance (« Ready », « Saved », « Backup saved: … », messages d'erreur…) ;
9. à droite, le zoom des graphes et des layouts : bouton de réduction (Ctrl+-), curseur, bouton d'agrandissement (Ctrl+=) et pourcentage ; ils sont grisés sur les autres feuilles.

> **Conseil** : avec **Preferences › Services › Extended diagnostic log**, chaque message de la barre d'état est aussi écrit, avec son heure, dans le fichier variance.log du dossier de configuration (bouton **Open the log folder** des préférences).

## Les notes autocollantes

Une note autocollante est un pense-bête collé sur une feuille : ce qu'il reste à vérifier, une précaution, une idée. Elle est enregistrée avec le projet mais n'apparaît ni à l'impression ni à l'export.

1. Affichez la feuille, puis **Objects › Sticky Note** et une couleur (**Yellow**, **Red**, **Blue**, **Green**, **Purple**, **Orange**) ; **Sticky Note** du menu contextuel du navigateur et du bouton de nouvelle feuille du ruban créent une note jaune.
2. La note apparaît au-dessus de la feuille, avec le champ « Type a note… » : tapez le texte.
3. Faites-la glisser par son en-tête « Note » pour la déplacer (elle reste dans la zone centrale).

Les trois boutons de l'en-tête : ● change la couleur (Yellow, Red, Blue, Green, Purple, Orange, Gray) ; – réduit la note à sa première ligne, en italique (« (empty) » si elle est vide), et ▢ la rouvre ; ✖ la supprime. Dans le navigateur, une icône de note signale les feuilles qui en portent, et l'info-bulle donne leur nombre. Les modifications d'une note s'annulent comme les autres ; des frappes rapprochées forment une seule étape.

## Les raccourcis clavier

Voici la liste complète des raccourcis de Variance. **Help › Keyboard Shortcuts** en affiche l'essentiel dans une fenêtre. Ctrl désigne la touche Ctrl (Cmd sur macOS) ; Maj la touche Majuscule.

Les raccourcis d'édition (annuler, couper, copier, coller, tout sélectionner, exclure…) ne s'appliquent pas pendant la frappe dans un champ de texte (cellule en cours de modification, champ d'une fenêtre, note) : là, Ctrl+Z, Ctrl+C, Ctrl+V, Ctrl+A agissent sur le texte.

### Fichiers

| Raccourci | Action |
|---|---|
| Ctrl+N | nouveau projet (fenêtre Start) |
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
| Ctrl+PgPréc / Ctrl+PgSuiv | feuille précédente / suivante |
| Alt+1 | aller à la section Tables |
| Alt+2 | aller à la section Notes |
| Alt+3 | aller à la section Results |
| Alt+4 | aller à la section Graphs |
| Alt+5 | aller à la section Layouts |
| Ctrl+1, Ctrl+2, Ctrl+3 | premier, deuxième, troisième onglet d'une feuille de résultats |
| Ctrl+Tab / Ctrl+Maj+Tab | onglet de résultats suivant / précédent |
| Ctrl+Maj+A | réglages de l'analyse |
| F9 | recalculer toutes les analyses |
| Maj+F9 | nouvelle simulation (analyses de la famille Simulate) |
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

### Graphes et layouts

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

Dans le champ de texte d'un objet (Inspector ou fenêtre **Format Object**), Ctrl+Maj+= met la sélection en exposant et Ctrl+= en indice.

## Les préférences

**Tools › Preferences…** ouvre la fenêtre **Preferences**. Ses réglages sont rangés en rubriques repliables : **View** et **Saving and Printing** sont ouvertes, les autres se déplient d'un clic. En bas : **OK** applique et enregistre les préférences, **Cancel** abandonne les changements, **Restore defaults** remet toutes les valeurs par défaut dans la fenêtre (la liste des fichiers récents est conservée ; cliquez ensuite **OK** pour les appliquer). Les préférences sont propres à votre compte : elles sont enregistrées dans le fichier preferences.json du dossier de configuration (%APPDATA%\Variance sous Windows), pas dans les projets.

### View

| Réglage | Effet | Défaut |
|---|---|---|
| **Theme** | System (celui du système), Light ou Dark ; aussi **View › Theme** et le bouton lune/soleil | Light |
| **Units** | Centimeters ou Inches : règles, grille, taille des pages et des graphes | Centimeters |
| **Read 1-2-2030 as** | **1 February** (jour d'abord) ou **2 January** (mois d'abord) : lecture des dates ambiguës | 1 February |
| **Table font size** | taille du texte des tables (8 à 24 points) | 13 |
| **Use a true minus sign (−) instead of a hyphen in graphs** | vrai signe moins dans les graphes | cochée |
| **Show tooltips** | affiche les info-bulles | cochée |
| **Autocomplete titles** | complète les libellés de lignes des tables à partir de ceux déjà saisis | cochée |
| **Show data tables together with their results in the navigator** | section « Tables and Results » | décochée |

### File & Printer

| Réglage | Effet | Défaut |
|---|---|---|
| **Automatic backup every (minutes, 0 = never)** | intervalle de la sauvegarde automatique (0 à 120) | 5 |
| **Also back up when going to another sheet** | sauvegarde aussi à chaque changement de feuille | décochée |
| **Offer to recover unsaved work at startup** | fenêtre **Recover Unsaved Work** au démarrage | cochée |
| **Decimal separator (copy and export)** | point ou virgule décimale dans le texte copié (tables, résultats) et dans l'export des tables en CSV ou en texte (`System`, `Point (.)` ou `Comma (,)`) | System |

### Graph Defaults

| Réglage | Effet | Défaut |
|---|---|---|
| **Default palette** | palette des nouveaux graphes | Standard |
| **Plot area (pt)** | largeur et hauteur de la zone de tracé des nouveaux graphes (40 à 1000 points) | 260 × 200 |
| **Font** | police des graphes créés par les commandes « New Graph » | Arial |
| **Error bars** | barres d'erreur proposées par la fenêtre **New Graph** : Sd, Sem, Ci95, Range, Iqr ou None | Sd |
| **Scatter plots** | disposition des nuages de points (Standard, Classic, Expanded) des graphes créés par les commandes « New Graph » | Standard |
| **Symbol size**, **Line width** | taille des symboles (1 à 30) et épaisseur des lignes (0,25 à 10) des graphes créés par les commandes « New Graph » | 6 et 1 |

La palette et la taille de la zone de tracé s'appliquent à tous les nouveaux graphes, y compris celui que crée la fenêtre Start ; la police, la disposition des nuages, la taille des symboles et l'épaisseur des lignes s'appliquent aux graphes créés ensuite par **Sheet › New Graph…** et les autres commandes de création de graphe.

### Analysis

| Réglage | Effet | Défaut |
|---|---|---|
| **Significant digits** | chiffres significatifs des nouvelles analyses (1 à 15) | 4 |
| **P value format** | Standard, Detailed, Apa ou Nejm : présentation des P des nouvelles analyses | Standard |

Ces deux réglages donnent les valeurs initiales de **Significant digits** et **P value format** dans les paramètres de chaque nouvelle analyse ; une analyse existante se règle par **Format › Decimal Places…**.

### Notes Sheet

- **Create a notes sheet with each new table** : chaque nouvelle table (créée ou importée) reçoit des notes rattachées, nommées « Notes – » suivi du nom de la table (décochée par défaut).
- **Default constants:** la liste des constantes des nouvelles notes, avec leur nom et leur valeur ; ✖ en retire une, **+ Add constant** en ajoute une. Par défaut : Study, Date, Investigator, Method, Lab notebook.

### File Locations

Quatre dossiers proposés par les fenêtres de fichiers : **Projects** (ouvrir, enregistrer, importer), **Exports** (exports et PDF), **Scripts** et **Templates and examples** (dossier des exemples de la fenêtre Start). Tapez un chemin ou choisissez un dossier avec le bouton … ; laissé vide (« (last used) »), c'est le système qui choisit, en général le dernier dossier utilisé.

### Services

- **Extended diagnostic log** : écrit chaque message de la barre d'état dans le fichier variance.log ;
- **Open the log folder** : ouvre le dossier de configuration de Variance ;
- **Show hidden warnings again** : réaffiche les alertes masquées (comme **View › Show Hidden Warnings Again**).

## Erreurs fréquentes et conseils

- **« Le menu Format n'a pas la commande que je cherche ».** Son contenu dépend de la feuille active : affichez d'abord la table, le graphe ou le layout concerné.
- **« Une commande est grisée ».** Elle ne s'applique pas à la feuille active (une analyse sur un type de table qui ne lui convient pas, une commande d'objets sans objet sélectionné). L'info-bulle d'un bouton grisé reste lisible.
- **« L'Inspector a disparu ».** Il est masqué par défaut ; affichez-le avec le bouton à droite de la barre de menus ou **View › Inspector**.
- **« Ctrl+Z n'annule pas ma dernière opération ».** Un champ de texte a le clavier : validez ou quittez-le d'abord.
- **« F2 ne renomme pas la feuille ».** Dans une table, F2 modifie la cellule ; renommez par double-clic dans le navigateur ou **Sheet › Rename…**.
- **Retrouver une feuille dans un grand projet** : le champ **Search…** du navigateur, **Edit › Find…** (Ctrl+F), la liste de la barre d'état ou le volet **Linked sheets**.
- **Comparer deux feuilles** : **View › Split View › Two Sheets Side by Side** ou **Two Sheets, One Above the Other**.

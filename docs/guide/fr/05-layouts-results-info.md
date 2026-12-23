# Planches, résultats et feuilles de notes

Ce chapitre traite de quatre sortes de feuilles que les chapitres précédents ont seulement croisées. Les **planches** assemblent plusieurs graphes, textes et images sur une page, pour fabriquer une figure de publication. Les **feuilles de résultats** montrent ce que calcule une analyse : onglets de résultats, tables de sortie, graphes, valeurs exclues, présentation des nombres. Les **feuilles de notes** gardent les constantes et les notes de l'expérience, avec une mise en forme de texte enrichi. Enfin, les **feuilles liées** regroupent toutes les feuilles reliées entre elles, et le chapitre se termine par la recherche dans le projet (**Rechercher**), les fichiers joints, les mémos vocaux et les notes autocollantes.

Ce qui concerne les menus, le ruban et le navigateur est décrit au chapitre « L'interface » ; les tables, au chapitre « Les tables de données » ; les graphes, au chapitre « Les graphes ». L'export et l'impression des planches sont au chapitre « Importer, exporter, imprimer ».

## Les planches

### Ce qu'est une planche

Une planche est une feuille de la section **Planches** du navigateur (raccourci Alt+5 pour y aller). C'est une page de papier sur laquelle on dispose :

- des **graphes**, qui restent liés à leurs feuilles de graphe : si les données ou le format d'un graphe changent, sa copie sur la page change aussi ;
- des **objets** : textes, cadres de texte, lignes, flèches, formes, images, tables incorporées, constantes liées (voir le chapitre « Les graphes » pour leur création et leur format) ;
- un **titre général**, un **format de page** (papier, orientation) et une **couleur de fond**.

Une planche ne contient aucune donnée. Elle montre les graphes tels qu'ils sont à l'instant où on la regarde, réduits ou agrandis pour tenir dans leur cadre. Supprimer un graphe le retire aussi des planches qui le montraient.

Un projet peut contenir autant de planches que nécessaire : une par figure d'article, une pour un poster, une pour une diapositive. Un même graphe peut figurer sur plusieurs planches.

### Créer une planche

1. **Feuille › Nouvelle planche…** (ou le bouton **Nouvelle planche…** du menu du bouton de nouvelle feuille du ruban, ou l'entrée **Ajouter une planche…** en bas de la section **Planches** du navigateur).
2. La fenêtre **Disposer les graphes sur une planche** s'ouvre : cochez les graphes à placer, réglez la grille (**Lignes**, **Colonnes**) et l'orientation (**Paysage**).
3. Cliquez **Créer la planche**. La feuille « Layout » (puis « Layout 2 », etc.) apparaît dans la section **Planches** et devient la feuille active.

Toute la création est une seule opération d'annulation (« Nouvelle planche »).

### La fenêtre « Disposer les graphes sur une planche »

La même fenêtre sert à créer une planche et à réorganiser une planche existante.

- **Lignes** et **Colonnes** : le nombre de lignes et de colonnes de la grille, de 1 à 10. À l'ouverture pour une nouvelle planche, Variance propose la grille la plus carrée qui contient tous les graphes (pour 5 graphes : 3 colonnes, 2 lignes). Si la grille choisie est trop petite pour les graphes cochés, Variance ajoute des lignes : aucun graphe n'est laissé de côté.
- **Paysage** : page en paysage. Cochée d'office dès que la grille proposée a plus d'une colonne.
- **Graphes** : la liste de tous les graphes du projet, chacun avec une case. Pour une nouvelle planche, tous sont cochés ; décochez ceux dont vous ne voulez pas.
- **Créer la planche** (nouvelle planche) ou **Réorganiser cette planche** (planche existante) applique ; **Annuler** ferme.

Les graphes cochés sont placés dans l'ordre de la liste, ligne par ligne, de gauche à droite, dans une grille dont les cellules se partagent la page avec une marge de 36 points (0,5 pouce) et un petit espace entre cellules. Si la planche a déjà un titre général, la grille démarre un peu plus bas pour le laisser respirer.

Pour réorganiser une planche existante, affichez-la, puis **Format › Grille des graphes…** (ou **Grille des graphes…** du menu contextuel de la page, ou le bouton **Disposer les graphes…** au-dessus de la page, ou **Disposer les graphes…** de l'Inspecteur). La fenêtre met en tête de liste, cochés et dans leur ordre, les graphes déjà placés, puis les autres graphes, décochés : cochez-en pour les ajouter.

> **Attention** : **Réorganiser cette planche** remplace la position et la taille de **tous** les graphes de la planche par celles de la grille. Les ajustements faits à la souris sont perdus (les textes et les autres objets de la page restent en place). De plus, la grille ne contient que **Lignes × Colonnes** cases : si vous cochez plus de graphes que de cases, les derniers sont ignorés sans avertissement. Vérifiez que le produit des deux nombres est au moins égal au nombre de graphes cochés.

> **Conseil** : annulez (Ctrl+Z) si la grille ne convient pas : le réarrangement est une seule étape (« Disposer les graphes »).

### Placer d'autres graphes

Trois méthodes ajoutent un graphe à une planche sans toucher aux autres.

**Par glisser-déposer depuis le navigateur.** Affichez la planche, puis faites glisser un graphe de la section **Graphes** vers la page. Quand le pointeur est au-dessus de la page, elle s'entoure d'un cadre bleu. Relâchez : le graphe est placé, centré sur le point de dépôt, à une taille telle qu'il occupe au plus la moitié de la largeur et la moitié de la hauteur de la page (sans jamais être agrandi au-delà de sa taille d'origine). Il est sélectionné, prêt à être déplacé ou redimensionné. Seuls les graphes peuvent être déposés : si vous déposez une autre feuille, Variance répond « Seuls des graphes peuvent être placés sur une planche ».

**Par la fenêtre « Ajouter un graphe à la planche ».** **Objets › Ajouter un graphe…** (ou **Ajouter un graphe…** du menu contextuel de la page) ouvre la liste des graphes du projet, avec la mention « Graphes à ajouter » (les graphes restent liés à la planche). Cochez les graphes, puis **OK**. Chaque graphe est placé au bord gauche de la marge, sous les graphes déjà présents, à sa taille d'origine (réduit seulement s'il est plus large que la page moins les marges), les uns sous les autres. Cette méthode est pratique pour empiler des graphes, moins pour une grille : vous les déplacerez ensuite à la souris.

**Par copier-coller.** Un graphe sélectionné sur une planche se copie (Ctrl+C) comme une image, que l'on peut coller dans un autre document ; coller une image sur une planche y place une image (un objet), pas un graphe lié. Utilisez les deux méthodes précédentes pour les graphes.

**Objets › Ajouter un graphe…** n'est disponible (non grisée) que lorsque la feuille active est une planche.

### Sélectionner, déplacer et redimensionner un graphe

Sur une planche, chaque graphe est un objet que l'on manipule comme les objets dessinés (voir « Modifier un graphe à la souris » au chapitre « Les graphes »).

- **Cliquer** un graphe le sélectionne ; Maj+clic ou Ctrl+clic ajoute ou retire un graphe de la sélection ; un glisser parti du fond de la page trace un rectangle de sélection.
- **Glisser** un graphe le déplace ; les flèches le déplacent d'un point, Maj+flèches de dix points.
- Les **huit poignées** autour d'un graphe sélectionné le redimensionnent ; les poignées d'angle conservent les proportions.
- **Double-cliquer** un graphe ouvre sa feuille de graphe, pour le modifier à la source (pour revenir à la planche, cliquez-la dans le navigateur ou utilisez Alt+5).
- **Suppr** (ou **Édition › Effacer**) retire le graphe de la planche ; la feuille de graphe, elle, n'est pas supprimée. **Couper** (Ctrl+X) copie l'image du graphe et le retire de la page.
- **Position et taille…** (menu contextuel d'un graphe) ou **Objets › Position et taille…** ouvre la fenêtre **Positionner l’objet** : **Gauche (pt)**, **Haut (pt)**, **Largeur (pt)** et **Hauteur (pt)**, pour placer le graphe au point près (une page A4 mesure 595 × 842 points).

La taille d'un cadre n'est pas la taille du graphe : Variance dessine le graphe à l'intérieur du cadre en conservant ses proportions, centré. Si le cadre n'a pas les mêmes proportions que le graphe, il reste donc de la place vide d'un côté. Surtout, **le graphe est mis à l'échelle en bloc, texte compris** : un graphe réduit de moitié a aussi des textes de moitié moins grands.

Les réglages précis d'un graphe placé sont aussi dans l'**Inspecteur** (section **Graphes sur la page**, voir plus bas).

### Aligner, répartir, égaliser

Le menu **Objets** agit sur les objets sélectionnés d'une planche. Voici ce qui est propre aux graphes.

- **Aligner** : **Gauche**, **Centre**, **Droite**, **Haut**, **Milieu**, **Bas**. Avec plusieurs objets sélectionnés, ils s'alignent sur le rectangle qui les contient tous ; avec **un seul** objet sélectionné, il s'aligne sur la **page**. Pour centrer un graphe sur la page : sélectionnez-le, puis **Aligner › Centre**.
- **Répartir** : **Horizontalement** ou **Verticalement** répartit les centres des objets à intervalles égaux entre le premier et le dernier ; il faut au moins trois objets (sinon : « Sélectionnez au moins trois objets pour les répartir »).
- **Aligner les axes X** : déplace verticalement les graphes sélectionnés (tous, si moins de deux sont sélectionnés) pour que les bas de leurs zones de tracé soient à la même hauteur, c'est-à-dire que leurs axes X soient alignés. **Aligner les axes Y** fait de même horizontalement : les bords gauches des zones de tracé, donc les axes Y, sont alignés. Le premier graphe de la sélection sert de référence. Ces deux commandes alignent les axes eux-mêmes et non les cadres, ce qui compte quand des graphes ont des marges différentes (légendes, titres d'axes plus larges).
- **Centrer sur la page** : centre sur la page le groupe formé par les graphes sélectionnés (tous, si aucun n'est sélectionné).
- **Même taille pour tous les graphes** : donne à tous les graphes (ou aux graphes sélectionnés, s'il y en a au moins deux) la largeur et la hauteur du premier.

Les autres commandes (**Mettre au premier plan**, **Mettre à l’arrière-plan**, **Grouper**, **Dégrouper**, **Verrouiller / déverrouiller**, **Dupliquer**, **Supprimer**, **Décalage**) sont décrites au chapitre « L'interface ». Un graphe placé n'est pas verrouillable : **Verrouiller / déverrouiller** ne concerne que les objets dessinés.

> **Conseil** : l'ordre habituel est : placer les graphes, **Même taille pour tous les graphes**, **Aligner les axes X** pour chaque rangée, **Aligner les axes Y** pour chaque colonne, **Répartir** pour régulariser les espaces, puis **Centrer sur la page**. Chaque commande est une étape d'annulation.

### Le format de page

- **Format › Format de page…** (ou **Format de page…** du menu contextuel de la page) ouvre la fenêtre **Format de page** : les boutons **A4**, **Lettre US**, **Légal US**, **A3** et **Personnalisé**, et la case **Paysage**. Avec **Personnalisé**, deux champs apparaissent : **Largeur (pt)** et **Hauteur (pt)**, de 100 à 3000 points, en portrait (largeur et hauteur de la page en portrait). **OK** applique.
- **Format › Portrait / Paysage** (ou la commande du menu contextuel) bascule l'orientation d'un seul geste.
- **Format › Couleur de fond…** ouvre la fenêtre **Couleur de fond** : un sélecteur de couleur (**Couleur**), blanc par défaut. Le fond d'une planche n'est jamais transparent.

Tailles proposées : A4 595 × 842 points (210 × 297 mm), Lettre US 612 × 792, Légal US 612 × 1008, A3 842 × 1191, en points (1 point = 1/72 pouce). Changer le format de page ne déplace pas les graphes : si vous passez de A4 à A3, la figure reste dans le coin supérieur gauche. Relancez ensuite **Grille des graphes…**, ou utilisez **Centrer sur la page**.

> **Conseil** : réglez d'abord le format de page (celui de la revue ou de l'imprimante), puis placez les graphes. Utilisez **Format revue** (dans **Format de page…**, l'**Inspecteur** de la planche ou **Formater les axes › Cadre et croisement**) pour appliquer en un clic l'un des 9 préréglages de largeurs de colonnes et de typographie de publication (*Nature* 89/183 mm, *Science* 55/120 mm, *Cell* 85/174 mm, *PNAS* 87/178 mm ou *PLOS* 190,5 mm).

### Le titre général

Le titre général est un texte centré en haut de la page, en gras, imprimé et exporté avec la figure. Il se saisit dans l'**Inspecteur** : sélectionnez la planche (aucun objet sélectionné), section **Page**, champ **Titre**. Effacez le texte pour retirer le titre.

Le titre est un texte simple : il n'accepte pas le balisage des exposants et des lettres grecques des textes de graphe, et on ne le déplace pas à la souris. Si vous voulez un titre mis en forme, placé à l'endroit voulu, ou des légendes de figure (« A », « B », « C » au-dessus de chaque graphe), utilisez des objets **Texte** (voir le chapitre « Les graphes »).

Ajouter ou retirer un titre ne déplace pas les graphes déjà placés ; **Réorganiser cette planche** en tient compte pour réserver la place du titre.

### Les panneaux de l'Inspecteur pour une planche

Affichez l'Inspecteur (bouton à l'extrémité droite de la barre de menus). Pour une planche il montre :

- **Objet sélectionné** : si un texte ou une forme est sélectionné, ses réglages (les mêmes que la fenêtre **Formater l’objet**) ;
- **Page** : la liste du papier (A4, Lettre US, Légal US, A3), la case **Paysage**, le champ **Titre** et le bouton de couleur **Arrière-plan** ;
- **Graphes sur la page** : une rubrique repliable par graphe placé (le graphe sélectionné est précédé de ▶). Elle contient la position (**x**, **y**) et la taille (**w**, **h**) en points, la case **Bordure** (un cadre noir fin autour du graphe), **Rotation** (**0°**, **90°**, **180°** ou **270°** : le graphe tourne d'un ou plusieurs quarts de tour dans le sens inverse des aiguilles d'une montre et remplit son cadre, largeur et hauteur échangées pour 90° et 270° ; ses textes tournent avec lui, une image collée dans le graphe garde son orientation) et le bouton **Retirer** (retire le graphe de la page). Plus bas, les boutons **Même taille** (tous les graphes prennent la taille du premier) et **Disposer les graphes…**.

Les modifications de l'Inspecteur s'appliquent aussitôt, et les modifications faites d'affilée dans un champ forment une seule étape d'annulation.

> **Attention** : la liste de l'Inspecteur retire (**Retirer**) un graphe de la page sans demander confirmation ; Ctrl+Z le rétablit.

### Objets sur une planche

Les textes, cadres de texte, lignes, flèches, rectangles, ellipses, arcs, images, tables incorporées et constantes liées se placent sur une planche comme sur un graphe : par le menu **Objets** (**Insérer**, **Table incorporée…**, **Valeur de notes ou résultats…**, **Image…**), par le groupe **Annoter** du ruban ou par le menu contextuel de la page. Ils sont positionnés en points depuis le coin supérieur gauche de la **page** (et non de la zone de tracé d'un graphe). Ils se manipulent exactement comme sur un graphe : voir « Dessiner et écrire sur le graphe » et « Tables incorporées, constantes liées et images » au chapitre « Les graphes ».

Usages courants sur une planche : lettres de panneaux (A, B, C), flèches et annotations qui désignent un détail d'un graphe, une table incorporée de statistiques descriptives sous la figure, une constante liée « n = 12 » qui suit l'analyse, une barre d'échelle, le logo du laboratoire.

### Préparer des graphes pour une planche

Parce que chaque graphe est réduit en bloc, texte compris, quelques précautions donnent une figure homogène :

1. Dimensionnez les graphes à leur taille finale, avec **Format › Taille du graphe** ou **Cadre et croisement** de **Formater les axes** (chapitre « Les graphes »), avant de les disposer sur la planche.
2. Appliquez **Format › Harmoniser sur un graphe modèle…** pour harmoniser les axes, les tailles, les polices et les jeux de données d'un ensemble de graphes (voir « Harmoniser plusieurs graphes sur un modèle »).
3. Placez les graphes et égalisez-les (**Même taille pour tous les graphes**).
4. Vérifiez à l'écran à 100 % (Ctrl+0) que les textes sont lisibles à la taille d'impression : une police de 8 points dans un graphe réduit à 60 % devient une police de moins de 5 points.

Pour un projet avec plusieurs figures, dupliquez la planche (**Dupliquer la feuille**) : la copie montre les mêmes graphes, que vous pouvez remplacer ou réarranger.

> **Conseil** : l'export en PDF garde le texte vectoriel ; c'est la meilleure option pour une figure de publication (chapitre « Importer, exporter, imprimer »). Pour exporter en une fois toutes les planches des feuilles liées, **Fichier › Exporter › Toutes les planches…**.

## Les feuilles de résultats

Une feuille de résultats est créée par **Analyser** (voir le chapitre « Premiers pas » pour une première analyse, et le tutoriel de statistiques pour les analyses elles-mêmes). Elle est rangée dans la section **Résultats** du navigateur (Alt+3 pour y aller). Elle ne contient pas de données : elle mémorise **quelle analyse** a été demandée, **sur quelles données**, **avec quels paramètres**, et en affiche le résultat, recalculé chaque fois que cela est nécessaire.

### Anatomie d'une feuille de résultats

De haut en bas :

1. **La barre de titre de la feuille** : l'icône, le nom complet de l'analyse (par exemple « Comparaisons de deux groupes »), puis les boutons **Paramètres…** (Ctrl+Maj+A), **Relancer la simulation** (seulement pour les analyses de la famille Simuler ; Maj+F9), **Copier** (copie l'onglet affiché dans le presse-papiers, Ctrl+C), **Copier les méthodes** (copie un paragraphe *Statistical Analysis* prêt pour un manuscrit précisant le test exact, les paramètres, le niveau de confiance et la version de Variance sur l'ensemble des 61 analyses), **Exporter…**, **Vérifier dans R…** (les 61 analyses) et **Vérifier dans Python…** (les 61 analyses avec NumPy/SciPy ; exporte les données et un script autonome qui refait l'analyse et compare chaque résultat à celui de Variance).
2. **La ligne « Table d’entrée »** : le nom de la table analysée, suivi de « · verrouillée » si les résultats sont figés. Si la table a été supprimée, un message orange le dit : « La table de données analysée par cette feuille a été supprimée (résultats orphelins). » (voir plus bas « Résultats orphelins »).
3. **Les avertissements** : les remarques de l'analyse (données insuffisantes, hypothèse douteuse, convergence incertaine…) s'affichent en orange, précédées de ⚠. Lisez-les : ils expliquent souvent un résultat manquant ou à interpréter avec prudence.
4. **Les onglets** : une rangée de boutons, un par page de résultats, puis ceux des tables de sortie (précédés de ⊞).
5. **Le contenu de l'onglet** : un tableau.

Si l'analyse n'a pas pu être calculée, la feuille affiche à la place l'erreur en rouge, précédée de ⚠ (par exemple, des données qui ne conviennent pas), et le nom de la feuille est en rouge dans le navigateur. Corrigez la cause (les données, les paramètres) : le calcul reprend tout seul. Une feuille jamais calculée affiche « Pas encore calculé. ».

### Les onglets de résultats

Les titres des onglets suivent la langue de l’interface lorsqu’une traduction existe. Dans le tableau, les libellés calculés et les phrases du résumé sont en anglais. La première colonne contient les libellés, les suivantes les valeurs. Les titres de section sont en gras, certaines lignes sont des séparateurs. Selon l'analyse, les onglets portent des noms comme **Résultats**, **Statistiques descriptives** ou **Résidus** : ils sont décrits à la section « Lire les résultats » de chaque analyse du tutoriel.

Les tests t (y compris à un échantillon), les ANOVA à un, deux et trois facteurs, la corrélation, les régressions linéaires simple et multiple (y compris de Poisson et binomiale négative), la régression logistique multiple, la régression de Cox, la régression non linéaire, la courbe ROC, les tables de contingence et l'analyse de survie ajoutent un dernier onglet, **Résumé des résultats**, qui énonce chaque test en phrases : la question posée (« Is there an effect of Dose? »), la part de la variance expliquée, la valeur P, la probabilité d'observer un effet aussi grand si l'hypothèse nulle était vraie, et la conclusion (« The effect is highly significant (P < 0.001). »). Les qualificatifs suivent le seuil α de l'analyse : **highly significant (P < 0.001)**, **significant (P < 0.01)**, **significant (P < α)**, puis **not significant at the α level**, complété par « though P < 0.1 » entre α et 0,1 quand α vaut au moins 0,05. Cet onglet se copie et s'exporte comme les autres, une phrase par ligne.

- Un clic sur un nom d'onglet l'affiche. **Ctrl+1**, **Ctrl+2**, **Ctrl+3** affichent les trois premiers onglets ; **Ctrl+Tab** et **Ctrl+Maj+Tab** passent au suivant et au précédent.
- Les colonnes se redimensionnent en faisant glisser le bord droit d'un en-tête.
- Un clic dans une cellule place le curseur dessus (un cadre l'entoure) : c'est la cellule visée par **Couleur de cellule**.
- **Ctrl+C** (ou **Tout sélectionner** puis **Copier**) copie tout l'onglet affiché, séparé par des tabulations, pour le coller dans un tableur ou un traitement de texte. Le séparateur décimal suit **Préférences › Enregistrement et impression › Séparateur décimal (copie et export)** (réglage régional du système par défaut).

Les valeurs numériques sont affichées avec le nombre de chiffres significatifs de l'analyse, et les valeurs P selon le style choisi (voir « Le format des nombres » plus bas). L'affichage est arrondi, les calculs ne le sont pas : un P affiché « <0.0001 » garde sa vraie valeur dans les calculs.

### Les tables de sortie

Certains onglets, marqués ⊞, ne sont pas des pages de texte mais de vraies **tables** : une courbe d'ajustement évaluée en de nombreux points, des valeurs transformées, des résidus, une courbe ROC, les valeurs des tests multiples… Au-dessus du tableau, une ligne rappelle le type et la taille, par exemple « Table XY, 40 lignes », avec deux boutons :

- **Tracer ces résultats** : crée un graphe de cette table de sortie. Il est rangé dans la section **Graphes** comme n'importe quel graphe, et reste lié à l'analyse : si les données ou les paramètres changent, il suit (voir « Les graphes des résultats » ci-dessous) ;
- **Analyser ces résultats** : ouvre la fenêtre **Choisir une analyse** pour analyser cette table de sortie à son tour. Les analyses s'enchaînent ainsi : modifiez la première, les suivantes sont recalculées.

Les en-têtes de la table de sortie sont les titres de ses jeux de données (les colonnes Y) ; la première colonne est le libellé des lignes ou la colonne X ; une éventuelle colonne « Erreur X » suit. Les nombres y sont affichés avec le même nombre de chiffres significatifs que les onglets de résultats.

La table de sortie n'est pas modifiable à la main : on ne tape pas dans ses cellules. On peut cependant en **exclure** des valeurs et leur donner un **format** de point, ce qui change ce que montrent les graphes et ce que voient les analyses suivantes (voir plus bas).

### Les graphes des résultats

Il y a trois façons d'obtenir un graphe d'une analyse.

- **Automatiquement.** Certaines analyses complètent le graphe des données (la courbe ajustée d'une régression, par exemple) ou créent un graphe de leur table de sortie (Bland-Altman, courbe ROC, transformations…), comme l'explique le chapitre « Premiers pas ». L'analyse et le graphe créé s'annulent en un seul Ctrl+Z.
- **Avec le bouton « Tracer ces résultats »** d'une table de sortie, ou avec l'icône de graphe d'une ligne de la rubrique **Tables de sortie** de l'Inspecteur (info-bulle « Représenter cette table »).
- **Avec Feuille › Nouveau graphe…**, la feuille de résultats étant active : le graphe porte sur la **première** table de sortie de l'analyse (voir le chapitre « Les graphes »).

Ces graphes se modifient comme tous les autres. Ce qu'ils ont de particulier : ils ne contiennent pas de données propres, ils lisent la table de sortie, et se redessinent donc aussitôt qu'on change les paramètres ou les données de l'analyse. Pour les analyses de comparaisons, le graphe des données peut en outre porter les comparaisons deux à deux, les lettres de groupes ou le tableau des effectifs à risque (voir « Comparaisons, lettres et effectifs à risque » au chapitre « Les graphes »).

Dans la feuille d'un graphe de résultats, **Format › Paramètres d’analyse…** (ou Ctrl+Maj+A) ouvre les paramètres de l'analyse qui a fourni la courbe ou la table : on peut retoucher l'analyse sans changer de feuille.

### Changer les paramètres de l'analyse

1. Affichez la feuille de résultats (ou un graphe qui en dépend).
2. **Ctrl+Maj+A**, ou **Format › Paramètres d’analyse…**, ou **Analyse › Paramètres d’analyse…**, ou le bouton **Paramètres…** de la feuille, ou le bouton de paramètres du groupe Analyses du ruban, ou **⚙ Analysis settings… (Ctrl+Maj+A)** de l'Inspecteur.
3. La fenêtre des réglages de l'analyse (son nom suivi de « - Paramètres ») s'ouvre avec les options actuelles, rangées en onglets propres à l'analyse (le premier est en général **Options**), plus un onglet **Jeux de données** (« Jeux de données à analyser »).
4. Modifiez, puis **OK**. L'analyse est recalculée aussitôt ; l'affichage revient au premier onglet.

La fenêtre est la même que celle de la création de l'analyse : **OK**, **Annuler**, **Par défaut** (restaure les paramètres par défaut de l'analyse) et la case **Enregistrer par défaut**. Les options propres à chaque analyse sont décrites dans le tutoriel de statistiques.

Si aucune analyse n'est associée à la feuille active, Variance répond « Aucune analyse ici : ouvrez une feuille de résultats (ou un graphe de résultats) pour en changer les paramètres, ou analysez d’abord ces données ».

> **Attention** : changer un paramètre change les résultats, parfois leur sens (test bilatéral ou unilatéral, correction des comparaisons multiples, niveau de confiance). Si vous avez déjà cité un résultat dans un texte, une planche ou un rapport, vérifiez-le : les constantes liées et les tables incorporées se mettent à jour d'elles-mêmes, mais pas ce que vous avez recopié à la main.

> **Attention** : des résultats **figés** refusent le changement : « these results are locked: unlock them to change the analysis ». Déverrouillez-les d'abord.

### Changer les données analysées

Pour refaire la même analyse sur d'autres données, sans la recréer, utilisez **Format › Données analysées…** (ou **Données analysées…** du menu contextuel d'un onglet de résultats). La fenêtre **Données analysées** propose :

- la liste **Analyser** : toutes les tables que l'analyse peut utiliser, c'est-à-dire les tables de données d'un type accepté par l'analyse et les tables de sortie d'autres résultats, présentées sous la forme « Feuille › Table de sortie ». Ne figurent pas dans la liste les résultats eux-mêmes ni ceux qui en dérivent : une analyse ne peut pas analyser ses propres résultats ;
- **Jeux de données analysés** : une case par jeu de données de la table choisie (« A - Control », « B - Treated »…). Décochez ceux qui ne doivent pas entrer dans l'analyse. Garder **tous** les jeux cochés revient à « tous, y compris ceux qu'on ajoutera plus tard » ;
- **OK** applique et recalcule ; **Annuler** ferme.

Si le nom de la feuille suivait l'ancienne table (« Table 1 – Two-Group Comparisons »), il suit la nouvelle (« Table 2 – Two-Group Comparisons »). Un nom que vous avez personnalisé ne change pas.

Refus possibles : « these results are locked: unlock them to change the data analyzed » ; « an analysis cannot analyse its own results » ; « … cannot analyze a … table » quand le type de table ne convient pas à l'analyse.

> **Attention** : une analyse porte sur au moins un jeu de données ; si vous les décochez tous, **OK** ne fait rien et la barre d'état demande d'en choisir au moins un. Pour écarter des valeurs particulières, excluez-les plutôt dans la table (voir « Exclure des valeurs »).

> **Conseil** : c'est la commande à utiliser quand on a deux séries d'expériences de même forme : faites l'analyse une fois, dupliquez la feuille de résultats (**Dupliquer la feuille**), puis pointez la copie vers l'autre table avec **Données analysées…**. Pour dupliquer d'un coup la table, l'analyse et le graphe sur de nouvelles données, voir plus bas « Dupliquer une feuille, des feuilles liées, une expérience ».

### Le recalcul

Les résultats sont **vivants**. Modifier une valeur, ajouter une ligne, exclure un point ou changer un titre de colonne dans la table recalcule les analyses qui l'utilisent, puis les graphes qui les montrent, puis les analyses enchaînées sur leurs tables de sortie. Rien à demander. Le calcul est ordonné : une analyse qui dépend d'une autre est recalculée après elle.

**Analyse › Tout recalculer** (ou le bouton de recalcul du groupe Analyses du ruban, ou **Tout recalculer** des menus contextuels de résultats) recalcule toutes les analyses du projet, dans l'ordre des dépendances. À utiliser par précaution après une longue session, ou pour vérifier qu'un résultat n'est pas resté figé. Les analyses figées ne sont pas recalculées. La barre d'état affiche « Toutes les analyses ont été recalculées ». À l'ouverture d'un projet, les résultats sont recalculés.

### Les simulations : Relancer la simulation

Les analyses de la famille **Simuler** tirent des nombres au hasard. **Analyse › Relancer la simulation** (Maj+F9, le bouton **Relancer la simulation** de la feuille ou du ruban, **Format › Relancer la simulation** sur un graphe de résultats) tire de nouveaux nombres et recalcule. Sur une analyse qui n'est pas une simulation, la commande répond « « Relancer la simulation » s’applique aux résultats d’une simulation » : une autre analyse redonnerait exactement les mêmes résultats. Voir le chapitre « Simulation » du tutoriel.

### Figer des résultats

Figer une feuille la protège de toute modification. Pour des résultats, c'est surtout la garantie que **les valeurs ne changent plus**, même si les données changent ensuite.

1. Affichez la feuille de résultats.
2. **Feuille › Verrouiller la feuille**, ou le bouton de verrou du groupe Feuilles du ruban, ou **Verrouiller / déverrouiller la feuille** du menu contextuel du navigateur, ou la case **Verrouiller les résultats (sans recalcul)** de l'Inspecteur.
3. La ligne « Table d’entrée » indique « · verrouillée » ; le nom de la feuille passe en italique dans le navigateur ; la barre d'état affiche « VERROUILLÉE ».

La même commande dégèle. Une feuille de résultats verrouillée n'est plus recalculée (même par **Tout recalculer**), n'accepte plus de nouveaux paramètres ni de nouvelles données analysées, et ne tient plus compte des changements de la table d'origine.

Quand figer ? Pour conserver le résultat publié d'une analyse pendant qu'on poursuit l'exploration des données ; pour garder une trace avant de corriger une valeur ; pour conserver un tirage de simulation. C'est aussi une protection contre la modification accidentelle.

> **Attention** : des résultats figés se périment en silence si les données changent. Déverrouillez-les et recalculez-les avant de rédiger un rapport. Les graphes et les constantes liées à des résultats figés continuent d'afficher leurs valeurs figées.

### Le format des nombres

**Format › Décimales…** (ou **Décimales…** du menu contextuel d'un onglet de résultats, ou le bouton du format des nombres du groupe Format du ruban) ouvre la fenêtre **Décimales des résultats**, qui règle deux choses :

- **Chiffres significatifs** : le nombre de **chiffres significatifs** des valeurs, de 1 à 15 (4 par défaut). Ce n'est pas un nombre de décimales : avec 4 chiffres significatifs, 12,3456 s'affiche 12,35 et 0,00123456 s'affiche 0,001235. Les zéros terminaux ne sont pas affichés (0,5 reste 0,5) ; les très petits ou très grands nombres passent en notation scientifique.
- **Format des valeurs p** : la présentation des valeurs P et de leurs résumés d'étoiles :

| Style (libellé de la liste) | Exemples |
|---|---|
| `Standard : 4 décimales, * à ****` | `0.2481 (ns)`, `0.0417 (*)`, `0.0063 (**)`, `0.0004 (***)`, `<0.0001 (****)` |
| `Détaillé : 6 décimales, * à ****` | `0.248133 (ns)` … `<0.000001 (****)` |
| `NEJM : 2 ou 3 décimales, * à ***` | `0.25 (ns), 0.042 (*), 0.006 (**), <0.001 (***)` |
| `APA : sans zéro initial, * à ***` | `.25 (ns), .042 (*), .006 (**), <.001 (***)` (pas de zéro avant la virgule) |

Les styles NEJM et APA n'ont pas de niveau à quatre étoiles et donnent trois décimales sous 0,1 (pour distinguer 0,049 de 0,05). Les étoiles signifient : `ns` pour P ≥ 0,05, `*` pour P < 0,05, `**` pour P < 0,01, `***` pour P < 0,001, `****` pour P < 0,0001 (styles Standard et Détaillé).

**OK** applique le réglage et recalcule. Il s'agit de la présentation, pas des calculs. Les valeurs de départ des nouvelles analyses se règlent dans **Préférences › Analyse** (chapitre « L'interface »). Ce réglage fait partie des paramètres de l'analyse : il est refusé pour des résultats figés (« these results are locked… »).

Pour les tables **de données** (et non de résultats), le même bouton du ruban ouvre **Décimales** pour la table, avec un nombre de **décimales** fixé (voir le chapitre « Les tables de données »).

### Exclure des valeurs d'une table de sortie

Comme dans une table de données, on peut exclure une valeur d'une table de sortie : elle reste visible, en bleu, en italique et suivie d'un astérisque, mais elle n'est plus utilisée par les graphes de cette table ni par les analyses faites sur elle.

1. Affichez un onglet marqué ⊞ (une table de sortie).
2. Cliquez la valeur à exclure (dans une colonne de valeurs Y, et non dans la colonne X ou celle des libellés de lignes).
3. **Édition › Exclure ou inclure des valeurs** (Ctrl+Maj+D), ou le bouton d'exclusion du ruban, ou **Exclure / inclure la valeur** du menu contextuel de la cellule.
4. La barre d'état annonce « Valeur exclue » (ou, par le menu contextuel, « Valeur exclue des graphes et des analyses de ces résultats ») ; la même commande réintègre la valeur (« Valeur de nouveau incluse »).

Dans une page de résultats ordinaire (un onglet sans ⊞), l'exclusion n'a pas de sens : Variance répond « Les valeurs peuvent être exclues dans les tableaux de résultats (onglets marqués ⊞) », et « Sélectionnez d’abord une valeur Y du tableau de résultats » si la cellule n'est pas une valeur Y. La commande agit sur une valeur à la fois (la cellule sous le curseur). Pour écarter une valeur aberrante **des données de départ**, excluez-la plutôt dans la table de données : elle sera alors écartée de l'analyse elle-même.

### Couleurs de cellules

Dans une page de résultats, on peut colorer le fond d'une cellule pour la repérer (un P à vérifier, une valeur à citer). Cliquez la cellule, puis **Format › Couleur de cellule** (ou **Couleur de cellule** du menu contextuel de la cellule) et une couleur : Jaune, Rouge, Bleu, Vert, Violet, Orange, Beige, Gris ou Aucun pour la retirer. La couleur n'a aucun effet sur les calculs ni sur les graphes. Elle est enregistrée avec la feuille et s'attache à la **position** de la cellule (onglet, ligne, colonne) : si un changement de paramètres modifie la disposition des lignes, la couleur reste sur la même position, et non sur la même valeur.

La couleur de fond ne s'applique qu'aux pages de résultats (onglets sans ⊞), pas aux tables de sortie.

### Style des points sur une table de sortie

**Format › Style des points…** (ou **Style des points…** du menu contextuel, ou le bouton du ruban) donne à des points particuliers d'une table de sortie une couleur, un symbole ou une taille propres, dans tous les graphes de cette table. La fenêtre **Style des points** est décrite au chapitre « Les tables de données » (section « Style des points : des points mis en évidence »). Sur des résultats :

1. Affichez la table de sortie (onglet ⊞), puis cliquez la valeur à mettre en évidence : la fenêtre se prérègle sur ce jeu de données et cette ligne.
2. Ouvrez **Style des points…**. **Jeux de données de … à …** et **Lignes de … à …** désignent les valeurs concernées ; vous pouvez les élargir (plusieurs lignes, plusieurs jeux).
3. Cochez la propriété voulue (**Couleur**, **Symbole**, **Taille**), choisissez sa valeur, puis **OK** (« N point(s) mis en forme »). Pour annuler, choisissez **Rendre à ces points le format de leur jeu**.

Si l'onglet affiché n'est pas une table de sortie, Variance répond « Sélectionnez des valeurs dans une table de données ou dans le tableau de résultats ».

### Copier et exporter des résultats

**Copier** copie l'onglet affiché (page de résultats ou table de sortie) ; **Exporter…** (bouton de la feuille, ou **Fichier › Exporter › Cette feuille…**) enregistre les résultats dans un fichier (voir le chapitre « Importer, exporter, imprimer »). Pour déposer des résultats dans une figure, vous disposez aussi des **tables incorporées** et des **constantes liées** (chapitre « Les graphes » ; voir aussi « Utiliser les constantes dans les graphes et les planches » plus bas).

### Résultats orphelins

Si la table analysée est supprimée, la feuille de résultats devient **orpheline** : elle garde ses derniers résultats, signale « La table de données analysée par cette feuille a été supprimée (résultats orphelins). », affiche « Table d’entrée : (supprimée) », son nom est en rouge dans le navigateur et la barre d'état affiche le badge **ORPHELINE**. Pour la réparer, pointez-la vers une autre table avec **Format › Données analysées…** (ou annulez la suppression par Ctrl+Z).

## Les feuilles de notes

Une feuille de notes garde ce qu'on oublie de noter : la date de l'expérience, le numéro du cahier de laboratoire, le protocole, le lot de réactif, mais aussi des notes libres (conditions, incidents, décisions d'exclusion, interprétation). Elle est rangée dans la section **Notes** du navigateur (Alt+2 pour y aller). Elle se compose de deux zones : une liste de **constantes** (un nom et une valeur) et des **notes** de texte enrichi.

### Créer une feuille de notes et la lier à une table

1. **Feuille › Nouvelles notes**, ou **Nouvelle feuille de notes** du menu du bouton de nouvelle feuille du ruban, ou l'entrée **Ajouter des notes…** de la section **Notes** du navigateur.
2. Variance crée la feuille « Project info » (puis « Project info 2 », etc.) avec les constantes par défaut : Experiment date, Experiment ID, Notebook reference, Project, Experimenter, Protocol. Ce sont celles de **Préférences › Feuille de notes › Constantes par défaut :**, que vous pouvez changer (chapitre « L'interface »).
3. En haut de la feuille, la liste **Documents** indique ce que décrit la feuille : « Tout le projet » ou une table de données. Pour la lier à une table : choisissez la table dans la liste, ou **Format › Rattacher à une table…** (fenêtre **Rattacher à une table** : « Ces notes documentent : » **Tout le projet** ou **Table de données** et son nom, puis **OK**), ou la liste **Liée à** de l'Inspecteur.

Une feuille rattachée à une table fait partie de ses feuilles liées (voir « Les feuilles liées »). Une feuille de projet n'est rattachée à aucune table. La création automatique d'une feuille de notes par table (**Préférences › Feuille de notes › Créer une feuille de notes avec chaque nouvelle table**) est décrite au chapitre « Les tables de données ».

### Les constantes

La zone **Constantes** est un tableau à quatre colonnes : le numéro de ligne, le **Nom**, la **Valeur** et, à droite, une petite icône quand la valeur est un lien web. Une aide rappelle : « affichées sur les graphes et planches avec {info:Name} ; clic droit sur une ligne pour plus d’options ».

- **Saisir.** Cliquez dans une case **Nom** ou **Valeur** et tapez. Le nom sert de clé : deux constantes de même nom (sans tenir compte des majuscules) sont ambiguës ; la valeur est du texte (un nombre y est lu comme nombre quand on l'utilise).
- **Ajouter.** **+ Ajouter une constante** ajoute une ligne en fin de liste, nommée « Constant 1 », « Constant 2 »… (le premier nom libre).
- **Sélectionner des lignes.** Un clic sur le **numéro** d'une ligne la sélectionne ; Ctrl+clic ajoute ou retire une ligne ; Maj+clic sélectionne de la ligne d'ancrage à la ligne cliquée.
- **Déplacer.** Les boutons ⏶ et ⏷ (info-bulles « Monter les lignes sélectionnées » et « Descendre les lignes sélectionnées ») montent ou descendent les lignes sélectionnées d'un cran ; le bouton ✖ supprime les lignes sélectionnées (« Supprimer les lignes sélectionnées »). Les boutons sont grisés sans sélection.
- **Le menu contextuel** d'une ligne (clic droit sur le numéro, le nom ou la valeur) : **Monter la ligne**, **Descendre la ligne**, **Placer la ligne en haut**, **Placer la ligne en bas** ; **Couper**, **Copier**, **Coller**, **Coller transposé** ; **Tout sélectionner** ; **Insérer une ligne au-dessus**, **Supprimer la ligne** ; **Ouvrir le lien « … »** si la valeur est un lien ; **Importer du texte…**.
- **Copier et coller.** **Copier** et **Couper** mettent les lignes sélectionnées (toutes, si aucune n'est sélectionnée) dans le presse-papiers, une constante par ligne, nom et valeur séparés par une tabulation : on les colle dans un tableur ou un texte. **Coller** insère à la position de la première ligne sélectionnée (ou en fin de liste) les constantes d'un texte du presse-papiers, une par ligne (« nom<TAB>valeur », ou « nom = valeur »). **Coller transposé** lit deux lignes : les noms sur la première, les valeurs sur la seconde, séparés par des tabulations, comme dans une ligne d'en-tête et une ligne de valeurs d'un tableur. Si le presse-papiers ne contient aucune constante, la barre d'état répond « Le presse-papiers ne contient aucune constante (une ligne « nom<TAB>valeur » par constante) ».

Les commandes **Couper**, **Copier**, **Coller** et **Tout sélectionner** du menu **Édition** agissent sur la liste des constantes quand le curseur n'est pas dans les notes, et sur les notes quand il y est.

> **Conseil** : copiez une ligne d'en-tête et une ligne de valeurs depuis une table de saisie (« Date », « Lot », « Opérateur » au-dessus de leurs valeurs) et collez-les avec **Coller transposé** pour remplir plusieurs constantes d'un coup.

### Les notes

Sous les constantes, la zone **Notes** est un éditeur de texte libre. La barre d'outils au-dessus donne les mises en forme ; le texte reste du texte simple accompagné de balises discrètes (voir plus bas), de sorte qu'une note s'ouvre dans n'importe quel éditeur.

La barre d'outils de la zone **Notes** contient, de gauche à droite : **Gras** (Ctrl+B), **Italique** (Ctrl+I), **Souligné** (Ctrl+U), **Exposant** (Ctrl+Maj+=), **Indice** (Ctrl+=), le bouton de police à chasse fixe (« Police à chasse fixe pour la sélection »), un menu de **taille** du texte sélectionné (de 8 à 36 points), un menu de **couleur** du texte sélectionné (Noir, Rouge foncé, Rouge, Orange, Vert, Bleu, Violet, Gris), un menu d'insertion de caractères (lettres grecques, signes mathématiques, lettres européennes et symboles : **Lettres grecques…**, **Symboles mathématiques…**, **Lettres accentuées…**, **Pictogrammes…**), puis les boutons **Police…** et **Formater…** pour la police et le format des paragraphes de toutes les notes. Un rappel indique la police, la taille et l'interligne actuels.

Pour mettre en forme un passage : sélectionnez-le, puis cliquez le bouton (ou le raccourci). Le même geste sur un passage déjà dans ce format retire le format. Les mêmes commandes sont dans le menu **Format › Texte sélectionné** (**Gras**, **Italique**, **Souligné**, **Exposant**, **Indice**, **Police à chasse fixe**) et dans le menu contextuel des notes, avec **Couper**, **Copier**, **Coller**, **Police…**, **Taille**, **Couleur**, **Format du texte…** et **Importer du texte…**. **Format › Agrandir le texte** (Ctrl+Maj+.) et **Réduire le texte** (Ctrl+Maj+,) changent d'un point la taille de toutes les notes (de 4 à 96 points).

La mise en forme est enregistrée sous forme de balises dans le texte :

| Balise | Effet |
|---|---|
| `<b>…</b>` | gras |
| `<i>…</i>` | italique |
| `<u>…</u>` | souligné |
| `<sup>…</sup>` | exposant |
| `<sub>…</sub>` | indice |
| `<size=14>…</size>` | taille en points |
| `<color=#C00000>…</color>` | couleur |
| `<mono>…</mono>` | police à chasse fixe |

Dans l'éditeur, les balises restent visibles, en teinte atténuée ; à l'impression, à l'export en PDF ou en Word, le texte mis en forme est dessiné sans balises. Un texte qui n'est pas exactement l'une de ces balises (« p<0.05 », « a <b ») est du texte ordinaire. Vous pouvez écrire les balises à la main.

> **Conseil** : pour écrire « p < 0,05 » ou « n ≥ 6 » sans souci, tapez les signes tels quels ; seules les balises ci-dessus sont interprétées. Pour les caractères du type μ, ±, °, utilisez le menu des caractères (ou copiez-les depuis un autre texte).

### Police et format des notes

Deux fenêtres règlent la présentation de **toutes** les notes de la feuille ; leurs réglages s'enregistrent avec la feuille.

**Format › Police du texte…** (ou le bouton **Police…**, ou **Police…** du menu contextuel des notes) ouvre la fenêtre **Police du texte** :

- **Police** : « Arial (proportionnelle) » ou « Courier New (chasse fixe) » ;
- **Taille** : de 4 à 96 points (11 par défaut) ;
- **Couleur** : la couleur du texte ;
- **Style** : les cases **Gras** et **Italique**, qui mettent toutes les notes en gras ou en italique.

**Format › Format du texte…** (ou le bouton **Formater…**) ouvre la fenêtre **Format du texte**, dont les distances sont en pouces :

- **Gauche** : le retrait de gauche de toutes les lignes ;
- **Paragraphe** : le retrait supplémentaire de la première ligne de chaque paragraphe ;
- **Droite** : le retrait de droite ;
- **Espacement des tabulations** : la distance entre deux taquets de tabulation (0,5 par défaut ; minimum 0,05) ;
- **Interligne** : en lignes (1 = simple ; 1,5 ; 2 = double ; de 0,5 à 5) ;
- **Retour à la ligne** : les lignes passent à la ligne au retrait de droite ; décochée, une ligne ne se termine qu'à un retour à la ligne et une barre de défilement horizontale apparaît.

Les valeurs hors limites sont ramenées dans les limites. **OK** applique ; **Annuler** ferme sans rien changer.

### Les liens web

Une adresse qui commence par `http://`, `https://` ou `www.` est reconnue comme un lien, dans les notes comme dans la valeur d'une constante. Dans les notes, elle s'affiche en bleu : pointez-la pour voir « Ctrl+clic pour ouvrir … », puis **Ctrl+clic** pour l'ouvrir dans le navigateur web (« Ouvert : … » dans la barre d'état ; « Impossible d’ouvrir … » si le système refuse). Dans la liste des constantes, une valeur qui est entièrement un lien s'affiche en bleu, avec à droite un bouton (« Ouvrir … ») et, dans le menu contextuel, **Ouvrir le lien « … »**. Une adresse en `www.` est ouverte en `https://`.

Vous pouvez conserver ici un lien web vers le protocole ou le cahier de laboratoire électronique. Sur ordinateur, un lien `file:///` peut aussi pointer vers un document local. Vérifiez le chemin affiché avant de confirmer. Variance bloque les liens vers les partages réseau, les exécutables et les types de fichiers inconnus.

### Importer des notes

**Format › Importer du texte…** (ou le bouton **Importer du texte…** de l'en-tête de la feuille, ou le menu contextuel des constantes et des notes) lit un fichier texte (txt, csv, dat, prn, tsv ; ou tout fichier) et en ajoute les constantes et les notes à la feuille :

- si le fichier contient des sections `<Info>…</Info>` et `<Notes>…</Notes>`, leur contenu est repris : les lignes de `<Info>` deviennent des constantes, le contenu de `<Notes>` devient des notes ;
- sinon, **tout le fichier** devient des notes.

Une ligne de constante se lit « nom », une tabulation et la valeur, ou « nom = valeur » ; sont aussi acceptés une virgule, un point-virgule ou deux-points comme séparateur (le premier trouvé dans cet ordre : tabulation, =, virgule, point-virgule, deux-points ; les guillemets autour des mots sont retirés). Attention : une valeur qui contient elle-même une virgule, comme « Date: 12 mars, 2025 », est coupée à la virgule si la ligne n'a pas de tabulation ni de « = » ; préférez la tabulation ou « = ».

L'import **ajoute** sans rien effacer. Une constante qui existe déjà (même nom, sans tenir compte des majuscules) prend la nouvelle valeur ; les nouvelles s'ajoutent en fin de liste. Les notes sont ajoutées à la suite des notes existantes, séparées d'une ligne vide, sauf si ce texte s'y trouve déjà : réimporter le même fichier ne change donc rien. La barre d'état annonce, par exemple, « 3 constante(s) et notes importées ». Un fichier sans constante ni note produit l'erreur « the file contains neither constants nor notes ».

À l'inverse, **Fichier › Exporter › Cette feuille…** sur une feuille de notes enregistre un PDF mis en page, un document Word ou un fichier texte avec les sections `<Info>` et `<Notes>` que **Importer du texte…** sait relire (chapitre « Importer, exporter, imprimer »). On peut ainsi transporter les constantes et les notes d'un projet à un autre.

À l'import d'un fichier de données, les sections `<Info>` et `<Notes>` du fichier vont dans la feuille de notes de la table, et non dans les données (chapitre « Les tables de données »).

### Utiliser les constantes dans les graphes et les planches

Une constante n'est pas faite pour rester dans la feuille : on l'affiche sur une figure sans la recopier. **Objets › Valeur de notes ou résultats…** (sur un graphe ou une planche) insère un texte `{info:Nom}` qui est remplacé par la valeur courante de la constante : changez la valeur dans la feuille de notes, tous les graphes et planches qui l'affichent sont mis à jour. La fenêtre d'insertion, qui propose aussi les valeurs des résultats d'analyses (`{result:…}`), est décrite à la section « Constantes liées » du chapitre « Les graphes ».

Le nom est cherché sans tenir compte des majuscules, dans la **première** feuille de notes du projet (dans l'ordre du navigateur) qui possède une constante de ce nom, pas forcément la feuille liée à la table du graphe. Si deux feuilles ont des constantes de même nom avec des valeurs différentes, donnez-leur des noms distincts.

## Les feuilles liées

### Que sont les feuilles liées ?

Les **feuilles liées** sont les feuilles reliées entre elles par des références : une table de données, les analyses qui l'utilisent, les graphes de ces données et de ces analyses, les planches qui montrent ces graphes, les notes rattachées à la table, et les analyses enchaînées sur des tables de sortie. Elles permettent de manipuler « toute une expérience » d'un coup.

Une planche qui montre des graphes de plusieurs tables est liée à chacune d'elles, mais ne relie pas ces tables entre elles (sauf si vous demandez les feuilles liées à la planche elle-même, qui comprennent alors toutes les feuilles de ses graphes).

Quand d'autres feuilles sont liées à la feuille active, le volet **Feuilles liées** du navigateur en dresse la liste (chapitre « L'interface »). **Ouvrir une feuille liée** (menu contextuel du navigateur) et le bouton des feuilles liées de la barre d'état y mènent. **Feuille › Feuilles liées › Galerie des feuilles liées** affiche une vignette par feuille liée.

### Dupliquer une feuille, des feuilles liées, une expérience

Trois commandes copient, avec des portées différentes.

- **Dupliquer la feuille** (menu **Feuille**, menu contextuel du navigateur, menu **Dupliquer** du ruban) copie **une** feuille. La copie reçoit un nom unique (« Table 2 » pour « Table 1 »). Une table est copiée avec ses valeurs ; une feuille de résultats copiée est recalculée. La copie pointe vers les mêmes données que l'original.
- **Feuille › Feuilles liées › Dupliquer les feuilles liées…** copie **toutes les feuilles liées** : table, analyses, graphes, planches, notes rattachées. Les copies sont reliées entre elles (le graphe copié lit la table copiée, l'analyse copiée analyse la table copiée), et leurs noms sont précédés de « Copy of ». Les analyses copiées sont recalculées. La première feuille copiée devient la feuille active, et la barre d'état annonce « Feuilles liées dupliquées ». C'est le moyen de partir d'une expérience terminée pour en traiter une autre variante sans toucher à l'original.
- **Feuille › Feuilles liées › Copier les feuilles liées avec une table vide…** (aussi dans le menu contextuel du navigateur et le menu **Dupliquer** du ruban) les copie de même, avec le préfixe « New », **mais vide les tables de données** : elles gardent leur structure (type, titres de colonnes, nombre de jeux) et perdent leurs valeurs. Les analyses, les graphes, les planches et les notes sont conservés. Il ne reste qu'à saisir ou coller les nouvelles données : les analyses se calculent, les graphes se tracent, la figure de la planche se met à jour. La barre d'état le rappelle : « Feuilles liées copiées avec une table vide : saisissez de nouvelles données, elles seront analysées et tracées comme l’original ».

Les copies reprennent l'étiquette de couleur, l'état de verrouillage, les notes autocollantes et les fichiers joints de chaque feuille (comme **Dupliquer la feuille**). Un projet contient au plus 100 tables de données et 100 planches.

> **Conseil** : **Copier les feuilles liées avec une table vide** est l'outil des expériences répétées : faites une fois l'analyse et la figure, puis, pour chaque nouvelle série, lancez la commande, collez les nouvelles valeurs dans la table vide, et vous retrouvez une figure et des statistiques de même présentation. Pour répéter l'opération dans d'autres projets, enregistrez les feuilles liées comme méthode.

**Feuille › Feuilles liées › Réutiliser les analyses et graphes d’une autre table…** (aussi dans le menu contextuel du navigateur et le menu **Dupliquer** du ruban) part au contraire d'une table qui contient déjà ses données : la table active, ou celle d'où vient la feuille active. La fenêtre **Réutiliser des analyses et graphes** liste, table par table, les analyses et les graphes des autres tables du projet qui conviennent à son type : une analyse qui accepte ce type de table, un graphe d'un type proposé pour lui ; une analyse ou un graphe de la sortie d'une analyse suit l'analyse dont il vient. Cochez ceux à reconstruire : la fenêtre annonce combien d'analyses et de graphes seront créés (« 1 analyse et 1 graphe seront créés » ; une analyse dont une sortie est utilisée est ajoutée d'office). **Préfixe du nom des nouvelles feuilles** précède le nom des nouvelles feuilles. **OK** crée d'abord les graphes de la table, avec le type et la présentation des modèles (axes, tailles, polices, formats des jeux, comme **Harmoniser sur un graphe modèle…**), puis les analyses avec les mêmes réglages et les mêmes jeux de données (dans la limite des jeux de la table), puis les graphes de leurs sorties ; les courbes ajustées se placent sur les nouveaux graphes, et les comparaisons, les lettres et les tables des effectifs à risque suivent les nouvelles analyses. Le tout s'annule en une fois par **Édition › Annuler** ; une analyse qui ne peut pas se calculer sur la table est signalée dans la barre d'état.

### Enregistrer, imprimer, envoyer, supprimer des feuilles liées

Les autres commandes du sous-menu **Feuille › Feuilles liées** :

- **Étiquette pour toute la famille** : une même étiquette de couleur pour toutes les feuilles liées (Jaune, Rouge, Bleu, Vert, Violet, Orange, Gris, Aucun).
- **Enregistrer en projet…** : enregistre les feuilles liées dans un nouveau projet **.var** (nom proposé d'après la feuille active), avec les équations et les palettes du projet, et les fichiers joints à ces feuilles. Utile pour envoyer à un collègue une expérience sans le reste du projet.
- **Enregistrer en méthode…** : les enregistre dans un modèle **.vart** : les tables de données sont vidées et les résultats effacés ; les graphes, les planches, les analyses et leurs réglages sont gardés. Le modèle s'ouvre ensuite depuis la fenêtre Démarrer et se remplit de nouvelles données.
- **Imprimer** : ouvre la fenêtre **Imprimer** réglée sur les feuilles liées (chapitre « Importer, exporter, imprimer »).
- **Courriel** : prépare un message électronique avec les feuilles liées en pièce jointe (la barre d'état donne le chemin du fichier à joindre).
- **Supprimer les feuilles liées…** : les supprime toutes après la confirmation « Supprimer ces N feuilles liées (données, analyses, graphes, planches) ? ». Un Ctrl+Z les rétablit toutes.

**Fichier › Exporter › Tous les graphes…** et **Toutes les planches…** exportent, dans un dossier à choisir, un fichier PDF par graphe ou par planche des feuilles liées à la feuille active (de tout le projet si aucune feuille n'est active). Les fichiers sont nommés d'après la feuille suivie de son numéro interne (« Layout_7.pdf », « Table 1_3.pdf »), de sorte que deux feuilles de même nom ne s'écrasent pas. La barre d'état annonce « N planche(s) exportée(s) dans … ».

> **Attention** : **Supprimer les feuilles liées…** supprime aussi la table de données d'origine. Si une planche regroupe des graphes de plusieurs tables, les graphes des autres tables ne sont pas supprimés, mais la planche l'est si elle fait partie des feuilles supprimées ; les autres tables la perdent. Vérifiez le nombre de feuilles annoncé avant de confirmer.

## Rechercher dans le projet

**Édition › Rechercher…** (Ctrl+F) ouvre la fenêtre **Rechercher**, qui cherche un texte dans tout le projet.

1. Tapez le texte à chercher (sans tenir compte des majuscules).
2. Cliquez **Rechercher** ou appuyez sur Entrée. La fenêtre indique « N résultat(s) » et liste les endroits trouvés. Si rien n'est trouvé, la barre d'état répond « « texte » est introuvable ».
3. Cliquez un résultat : Variance affiche la feuille. Pour une cellule d'une table, le curseur se place sur la cellule.

La fenêtre reste ouverte : on peut parcourir les résultats un à un ou lancer une autre recherche. Elle cherche dans :

| Lieu | Libellé du résultat |
|---|---|
| noms des feuilles | « Nom : nom de la feuille » |
| titres des jeux de données | « Nom : jeu de données 2 » |
| cellules et libellés de lignes des tables | « Nom : ligne 3, Control : 12.5 » |
| constantes (noms et valeurs) et notes des feuilles de notes | « Nom : infos » |
| titre, titres d'axes et textes d'un graphe | « Nom : texte du graphe » |
| libellés et valeurs des onglets de résultats | « Nom : résultats » |

La recherche s'arrête à 500 résultats. Elle ne cherche pas dans les planches, dans les tables de sortie de résultats (seulement dans leurs onglets de texte), dans les notes autocollantes ni dans les noms des fichiers joints. Elle n'a pas de commande de remplacement.

> **Conseil** : pour retrouver rapidement une feuille d'après son nom, le champ **Rechercher…** du navigateur est plus direct (chapitre « L'interface »). **Rechercher** sert surtout à retrouver une valeur, un nom d'échantillon ou le texte d'une note.

## Fichiers joints et mémos vocaux

Une feuille peut garder des fichiers : un enregistrement sonore (les remarques dictées pendant l'expérience), la photographie d'un gel, un document PDF de protocole, un fichier brut de l'appareil. Ils sont **enregistrés dans le projet** et le suivent quand on le déplace.

1. Affichez la feuille.
2. **Objets › Pièces jointes et mémos vocaux…**, ou la même commande du menu contextuel de la feuille dans le navigateur, ou le bouton de pièce jointe du groupe Feuilles du ruban (« Pièces jointes et mémos vocaux de la feuille »), ou **Mémo vocal…** du menu contextuel de la page d'un graphe ou d'une planche. Ces commandes ouvrent la même fenêtre.
3. La fenêtre **Pièces jointes et mémos vocaux** liste les fichiers attachés à **cette** feuille et leur taille. **Ouvrir / lire** affiche le nom du fichier et son type pour confirmation. Sur ordinateur, l’application associée ouvre le document. Dans le navigateur, le fichier est téléchargé. **Retirer** supprime la pièce jointe du projet. Les programmes, les scripts et les types de fichiers inconnus ne peuvent pas être ouverts de cette manière.
4. Pour enregistrer une note, cliquez **Enregistrer un mémo vocal** : Variance enregistre le son du micro (le périphérique d'entrée par défaut du système) et affiche « ● Enregistrement », la durée et un indicateur de niveau. **Arrêter et joindre** arrête l'enregistrement et le joint à la feuille sous le nom « Audio note 1.wav » (puis 2, 3…), au format WAV (mono, 16 bits, à la fréquence du périphérique) ; **Annuler**, ou la fermeture de la fenêtre, l'abandonne. Sans micro, un message l'indique dans la barre d'état.
5. Pour joindre un fichier existant, cliquez **Joindre un fichier (mémo vocal, document…)** et choisissez-le. La liste des types proposée par défaut est « Audio » (wav, mp3, m4a, ogg, flac) ; « Tous les fichiers » donne accès à tous les types.
6. **Fermer** ferme la fenêtre.

Une icône de trombone dans la barre d'état (avec l'info-bulle « N pièce(s) jointe(s) et mémo(s) vocal(aux) ») signale qu'une feuille porte des pièces jointes ; un clic ouvre la fenêtre.

Ce qu'il faut savoir :

- Un « mémo vocal » est un fichier son enregistré par Variance (**Enregistrer un mémo vocal**) ou un fichier existant que vous attachez. Pour jouer le fichier, Variance le copie dans un dossier temporaire (« Variance », dans le dossier temporaire du système) et le confie à l'application par défaut.
- Les fichiers sont **inclus dans le fichier du projet** : joindre une longue séance audio ou des images lourdes grossit d'autant le projet. Pour de gros fichiers, gardez-les à part et collez leur chemin ou leur adresse dans une constante ou une note Info.
- Supprimer la feuille supprime ses fichiers joints ; l'annulation (Ctrl+Z) les rétablit.
- Les fichiers joints suivent leur feuille dans **Enregistrer en projet…**, **Dupliquer les feuilles liées…**, **Copier les feuilles liées avec une table vide…** et **Dupliquer la feuille** : chaque copie reçoit sa propre copie du fichier.

## Les notes autocollantes

Une note autocollante est un pense-bête collé sur une feuille, par-dessus elle, qui n'apparaît ni à l'impression ni à l'export. Son principe et ses boutons sont décrits au chapitre « L'interface » (section « Les notes autocollantes ») ; en résumé :

1. **Objets › Note autocollante**, puis une couleur (**Jaune**, **Rouge**, **Bleu**, **Vert**, **Violet**, **Orange**).
2. Tapez le texte (« Saisissez une note… ») ; faites glisser la note par son en-tête « Note ».
3. Le bouton ● change la couleur (avec Gris en plus), – réduit la note à sa première ligne, ✖ la supprime.

Ce qu'il faut ajouter ici : **toute feuille** peut porter des notes autocollantes, y compris une planche, une feuille de résultats ou une feuille de notes. Elles sont enregistrées avec le projet et les modifications s'annulent. Elles s'affichent sur la feuille active (de nouvelles notes se décalent de 16 points pour ne pas se superposer) et leur icône apparaît dans le navigateur. Une note autocollante n'est pas cherchée par **Rechercher**.

Usages : « à refaire avec n = 12 » sur une table, « valeur 7 exclue : pipette bouchée » sur des résultats, « figure 2 de l'article » sur une planche. Pour une information qui doit être imprimée, utilisez plutôt une feuille de notes ou un texte sur la planche.

## Erreurs fréquentes

- **Des graphes illisibles sur une planche.** Chaque graphe est réduit en bloc, texte compris. Fixez la taille des graphes avant de les disposer sur la planche, harmonisez-les avec **Harmoniser sur un graphe modèle…**, puis égalisez-les avec **Même taille pour tous les graphes**.
- **Des retouches perdues après « Réorganiser cette planche ».** La position et la taille de tous les graphes sont remplacées par celles de la grille (les graphes en trop ne sont plus perdus : la grille gagne des lignes).
- **Un graphe déposé sur une planche qui n'apparaît pas.** Seuls les graphes se déposent. Vérifiez que la planche est la feuille active, et qu'une page est visible (zoom Ctrl+0).
- **Des axes qui ne s'alignent pas.** Alignez les cadres avec **Aligner**, mais les **axes** avec **Aligner les axes X** / **Aligner les axes Y** : les cadres incluent les titres et les légendes, dont la largeur varie.
- **Un titre général introuvable.** Il se saisit dans l'Inspecteur (section **Page**, champ **Titre**), pas dans un menu ni en double-cliquant sur la page.
- **Un P qui n'a pas changé après un changement de données.** Les résultats sont figés. Vérifiez « · verrouillée » sous le titre de la feuille et déverrouillez.
- **Des résultats « qui ne bougent plus » après un changement de paramètres.** Une fenêtre « … - Paramètres » fermée par **Annuler** ne change rien : cliquez **OK**.
- **Des chiffres affichés ne correspondent pas à la décimale attendue.** **Décimales…** règle des chiffres **significatifs**, pas des décimales ; les zéros terminaux ne sont pas affichés.
- **Une valeur « exclue » qui est toujours dans l'analyse.** L'exclusion dans une table de sortie ne touche que les graphes et analyses de cette table ; pour la retirer de l'analyse d'origine, excluez la valeur dans la table de données.
- **Un {info:Nom} qui affiche une autre valeur que celle attendue.** C'est la première feuille de notes du projet qui possède ce nom de constante qui est lue.
- **Des constantes importées à moitié.** Une valeur contenant une virgule ou un deux-points sans tabulation est coupée au premier séparateur ; utilisez une tabulation ou « = ».
- **Un mémo vocal qui ne s'enregistre pas.** Vérifiez que le micro est branché, choisi comme périphérique d'entrée par défaut du système et autorisé pour les applications de bureau (paramètres de confidentialité du système).

## Pour aller plus loin

- Chapitre « Les graphes » : créer et formater les graphes que l'on place sur une planche, harmonisation sur un graphe modèle, textes, images, tables incorporées et constantes liées.
- Chapitre « Les tables de données » : exclure des valeurs, couleurs de cellules, **Style des points**, feuilles de notes liées à une table.
- Chapitre « L'interface » : le navigateur (volet **Feuilles liées**, galeries, glisser-déposer), l'Inspecteur, les raccourcis, les préférences.
- Chapitre « Importer, exporter, imprimer » : exporter et imprimer une planche, une feuille de résultats ou une feuille de notes ; copier vers Word et PowerPoint.
- Tutoriel de statistiques : chapitre « Principes de statistique » (valeurs P, chiffres significatifs, affichage des P dans Variance), « Choisir une analyse », puis les chapitres de chaque analyse pour la lecture des onglets de résultats.

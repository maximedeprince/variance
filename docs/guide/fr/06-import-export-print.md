# Importer, exporter, imprimer

Ce chapitre traite de tout ce qui fait entrer des données dans Variance et de tout ce qui en fait sortir un résultat : l'**import** de fichiers texte et de classeurs (avec la mise à jour automatique des fichiers liés), l'**export** des graphes et des planches (PDF, SVG, PNG, TIFF…), l'export des tables et des résultats, la **vérification d'un résultat dans R ou Python**, la **copie** vers un autre logiciel, l'envoi vers **Word** et **PowerPoint**, l'envoi par **e-mail**, l'**impression**, puis l'automatisation : les **scripts** et l'outil en ligne de commande `variance-cli`.

Les menus, le ruban et le navigateur sont décrits au chapitre « L'interface » ; la saisie et le collage dans les tables, au chapitre « Les tables de données » ; les planches, les résultats et les feuilles de notes, au chapitre « Planches, résultats et feuilles de notes ». L'enregistrement des projets et des modèles est au chapitre « Premiers pas ».

## Importer des données

### Les voies d'entrée des données

Variance dispose de cinq façons d'amener des données dans une table :

| Voie | Pour quoi faire |
|---|---|
| **Fichier › Importer des données…** (bouton **Importer** du groupe Projet du ruban, ou glisser-déposer) | lire un fichier texte (.txt, .csv, .dat, .prn…), une ou plusieurs feuilles d'un classeur (.xlsx, .xls, .xlsb, .ods), ou une sélection de feuilles d'un fichier `.prism`, `.prismt`, `.pzfx`, `.xml` ou `.var` |
| **Édition › Collage spécial…** (Ctrl+Maj+V) | coller le texte du presse-papiers (copié depuis un tableur, un site web, un document) avec les mêmes options de séparateur, de titres et de valeurs manquantes |
| **Feuille › Liens entre feuilles…** | importer un fichier **et le lier** à la table, ou mettre à jour / rompre les liens existants |
| **Fichier › Ouvrir…** ou **Fichier › Ajouter des feuilles d’un fichier…** | ouvrir un projet `.var`, un fichier d'échange `.pzfx`/`.xml` ou un fichier `.prism`/`.prismt` (ou choisir les feuilles à ajouter au projet ouvert ; voir « Ouvrir un projet » au chapitre « Premiers pas ») |
| Un script (commandes `Import`, `InsertData`) | automatiser l'import de nombreux fichiers (voir « Les scripts » plus bas) |

Pour les images, **Objets › Image…** place un fichier image sur un graphe ou une planche (voir « Images » au chapitre « Les graphes ») ; pour les notes d'une feuille de notes, **Importer du texte…** (voir « Importer des notes » au chapitre « Planches, résultats et feuilles de notes »).

### Importer un fichier texte ou un classeur

1. Si vous voulez insérer les données dans une table existante, affichez d'abord cette table (et, si vous voulez les placer à un endroit précis, cliquez la cellule de départ). Pour créer une nouvelle table, n'importe quelle feuille convient.
2. **Fichier › Importer des données…** (ou le bouton **Importer** du ruban, ou glisser-déposer le fichier sur Variance). Le sélecteur s'ouvre sur « Tous les fichiers de données et Prism pris en charge » (texte, classeurs, `.prism`/`.prismt`, `.pzfx`/`.xml`, `.var`/`.vart`). Pour un fichier Prism, XML ou Variance à plusieurs feuilles, le sélecteur **Importer des feuilles** vous permet de ne cocher que les tables ou feuilles voulues ; pour un fichier texte ou un classeur, l'assistant **Importer** s'ouvre.
3. La fenêtre **Importer** s'ouvre. Elle rappelle le fichier (« Fichier : … ») et propose cinq pages sous forme d'onglets : **Source**, **Affichage**, **Filtre**, **Placement** et **Notes**. Les pages sont décrites une à une ci-dessous.
4. Réglez les options. L'aperçu de la page **Affichage** montre, en direct, ce qui sera importé avec les réglages courants.
5. Cliquez **Importer**. En cas de succès, la barre d'état affiche « Données importées » (ou « Données importées et liées au fichier » si vous avez coché l'option de lien) et la fenêtre se ferme ; en cas d'erreur, le message d'erreur apparaît dans la barre d'état et la fenêtre reste ouverte pour que vous corrigiez.

Le bouton **Annuler** abandonne ; le bouton **Enregistrer ces réglages par défaut** enregistre les réglages courants comme réglages par défaut des prochains imports (la barre d'état répond « Choix d’importation enregistrés par défaut »). L'import est une seule opération d'annulation : Ctrl+Z défait tout.

> **Conseil** : les réglages par défaut mémorisés sont ceux que la fenêtre propose à la prochaine ouverture. Si vous importez toujours des fichiers du même instrument (même séparateur, même valeur « manquant », même nombre de lignes d'en-tête), réglez-les une fois et cliquez **Enregistrer ces réglages par défaut**.

### La page « Source »

Elle dit **où** mettre les données et comment **lire** le fichier.

- Si une table est affichée, deux choix s'excluent : **Insérer dans la table de données « nom »** (les données sont insérées dans cette table, à la position réglée dans la page **Placement**) et **Dans une nouvelle table**. S'il n'y a pas de table affichée, seule la seconde est proposée.
- Quand **Dans une nouvelle table** est choisi : la liste **Type de table** donne le type de la nouvelle table (les huit types du chapitre « Les tables de données » : XY, Un facteur, Deux facteurs, Contingence, Survie, Proportions, Variables multiples, Imbriqué ; le défaut est **Un facteur**) et la case **Créer un graphe de la nouvelle table** (cochée par défaut) crée aussi le graphe automatique. Choisissez le type **avant** d'importer : les colonnes du fichier sont interprétées selon ce type (par exemple, pour une table XY, la première colonne devient les X).
- **Lier au fichier : le réimporter automatiquement à chaque modification** : lie la table au fichier (voir « Fichiers liés et mise à jour » plus bas).
- Pour un **classeur**, la liste **Feuille de calcul** donne les feuilles du classeur ; la première est choisie d'office. Lors d'un import dans une nouvelle table depuis un classeur multi-feuilles, cochez **Importer plusieurs feuilles de calcul (une table par feuille)** pour sélectionner les feuilles voulues. Pour un **fichier texte**, la liste **Séparateur des valeurs** propose **Détecter automatiquement**, **Tabulation**, **Virgule**, **Point-virgule** et **Espaces**.
- **Sous-colonnes (réplicats) par jeu** (de 1 à 50) : le nombre de sous-colonnes (réplicats) de chaque jeu de données dans la table de destination. Avec 1, chaque colonne du fichier devient un jeu de données ; avec 3, les colonnes du fichier sont regroupées par trois (voir « Formats de saisie des Y » au chapitre « Les tables de données »).

Une ligne d'aide rappelle les formats lus : fichiers texte (.txt, .csv, .dat, .prn) et classeurs (.xlsx, .xls, .xlsb, .ods).

### La page « Affichage »

Elle montre un **aperçu** du résultat de l'import, avec les réglages des autres pages déjà appliqués : titres de colonnes (en gras), numéro de chaque ligne, valeurs. Le message « N ligne(s) seront importées selon les choix actuels de Filtre et de Placement. » donne le nombre de lignes qui seront importées. Deux boutons radio règlent l'étendue de l'aperçu : **Afficher les 500 premières lignes** (par défaut) et **Afficher toutes les lignes (jusqu’à 10 000)**. L'aperçu n'affiche que les 40 premières colonnes. En cas de fichier illisible, l'erreur s'affiche en rouge à la place de l'aperçu.

C'est la page à regarder avant chaque import : si les colonnes sont toutes collées dans une seule, le séparateur est faux ; si une ligne de titres apparaît comme une ligne de données, réglez **Titres de colonnes** dans **Placement**.

### La page « Filtre »

Elle décide **quelles lignes et quelles valeurs** sont lues.

- **Texte signifiant une valeur manquante** : les mots qui désignent une valeur manquante, séparés par des virgules (le champ suggère « NA, N/A, ., - » ; les réglages d'origine sont NA, N/A, ., NaN et -). Une cellule qui contient l'un d'eux est importée vide.
- **Les valeurs suivies d’un astérisque (12*) sont importées comme exclues** (cochée par défaut) : un nombre suivi d'un astérisque est importé comme valeur exclue des analyses (voir « Exclure des valeurs » au chapitre « Les tables de données »). Décochez-la si l'astérisque a un autre sens dans votre fichier.
- **Ignorer des lignes en tête du fichier** : nombre de lignes à ignorer au début (en-têtes d'instrument, commentaires).
- **Importer au plus (0 = toutes les lignes)** : limite le nombre de lignes de données lues ; 0 signifie toutes.
- **Garder une ligne sur (décimation)** : ne garde qu'une ligne sur *n* (1 = toutes). Utile pour alléger un enregistrement très échantillonné.
- **Dépiler : un jeu de données par valeur d’une colonne de groupe** : pour un fichier « long » (une colonne de groupe, une colonne de valeurs). Quand la case est cochée, deux champs apparaissent : **Colonne de groupe** et **Colonne des valeurs** (numéros de colonnes du fichier, à partir de 1). Chaque valeur distincte de la colonne de groupe donne un jeu de données, qui contient les valeurs correspondantes de la colonne de valeurs. C'est la façon de passer d'un format « une ligne par individu » (groupe, mesure) au format « un jeu de données par groupe » des tables Un facteur.

### La page « Placement »

Elle règle **où** et **sous quelle forme** les données arrivent.

- Pour une nouvelle table : **Nom de la nouvelle table** (le nom du fichier, sans extension, par défaut).
- Pour une insertion dans la table affichée : **Insérer à la ligne** (ligne de départ, à partir de 1 ; la ligne du curseur par défaut) **et la colonne (0 = X ou libellés de lignes)** (colonne de départ ; 0 est la colonne des X ou des libellés de lignes, 1 le premier jeu de données ou, pour une table XY, la première colonne après les X…). Les valeurs importées écrasent celles qui se trouvent dans le rectangle visé.
- **Titres de colonnes** : **Détecter automatiquement**, **Première ligne du fichier** (la première ligne contient les titres des colonnes) ou **Aucun** (la première ligne est une ligne de données). La détection prend pour titres une première ligne de textes au-dessus d'une ligne de nombres.
- **Première colonne** : **Détecter automatiquement**, **Valeurs X** (la première colonne donne les X), **Libellés de lignes** (la première colonne donne les libellés des lignes) ou **Données** (c'est une colonne de données comme les autres).
- **Transposer : les lignes du fichier deviennent des colonnes** : échange lignes et colonnes avant l'import, pour un fichier où chaque série est écrite en ligne.

### La page « Notes »

Beaucoup d'instruments et de feuilles de calcul écrivent, en tête du fichier, des constantes (opérateur, date, lot) et des notes. Cette page indique ce qu'on en fait. Elle s'adresse aux feuilles de notes (voir « Les feuilles de notes » au chapitre « Planches, résultats et feuilles de notes »).

Pour chacune des deux rubriques, **Constantes** et **Notes**, trois choix :

- **Ne pas importer …** : on ignore cette section ;
- « Importer uniquement ce qui se trouve entre `<Info>` et `</Info>` » (ou `<Notes>` et `</Notes>` pour les notes) : on lit ce qui se trouve entre les balises, réglage par défaut ;
- **De la ligne … à la ligne …** : on lit les lignes indiquées du fichier.

La liste **Importer dans** de la rubrique **Feuille de notes** désigne la feuille de notes qui reçoit les constantes et les notes : par défaut « Les notes de la table (créées si besoin) », sinon l'une des feuilles de notes existantes. Un rappel précise que les sections `<Info>` et `<Notes>` doivent précéder les données. La page indique aussi ce qu'elle trouve : « Trouvé : N constante(s) et des notes ».

> **Conseil** : un fichier texte écrit par Variance pour une feuille de notes (**Fichier › Exporter › Cette feuille…** sur une feuille de notes) contient justement ces sections ; voir « Exporter une feuille de notes » plus bas.

### Importer dans une table existante ou dans une nouvelle table

Deux situations reviennent sans cesse.

**Un fichier par expérience, une table par fichier.** Choisissez **Dans une nouvelle table**, le **Type de table** adapté, laissez la case du graphe cochée, vérifiez l'aperçu, cliquez **Importer**. La nouvelle table prend le nom du fichier ; si les préférences le demandent, elle reçoit aussi sa feuille de notes (voir **Préférences › Feuille de notes › Créer une feuille de notes avec chaque nouvelle table** au chapitre « L'interface »).

**Compléter une table qui existe déjà.** Affichez la table, cliquez la cellule de départ, **Fichier › Importer des données…**, laissez **Insérer dans la table de données « nom »**, et réglez au besoin **Insérer à la ligne** **et la colonne (0 = X ou libellés de lignes)** dans **Placement**. Les valeurs importées remplacent le contenu du rectangle visé ; le reste de la table est inchangé. Pour importer plusieurs fichiers dans des colonnes successives, relancez l'import en augmentant le numéro de colonne.

> **Attention** : l'import dans une table existante **écrase** les cellules du rectangle visé sans avertissement (Ctrl+Z annule). Vérifiez la position avant de cliquer **Importer**.

### Exemples de réglages

| Fichier | Réglages |
|---|---|
| Export d'un tableur européen : séparateur « ; », virgule décimale | **Séparateur des valeurs** = **Point-virgule** ; vérifiez dans **Affichage** que les nombres sont bien lus comme des nombres (voir « Erreurs fréquentes ») |
| Enregistrement d'instrument : 12 lignes d'en-tête, puis des données | **Ignorer des lignes en tête du fichier** = 12 ; **Titres de colonnes** = **Première ligne du fichier** |
| Mesures en lignes : une ligne = un échantillon, une colonne = une date | **Transposer : les lignes du fichier deviennent des colonnes** |
| Fichier « long » : colonne « traitement », colonne « réponse » | **Dépiler…** avec **Colonne de groupe** : 1 et **Colonne des valeurs** : 2, type de table **Un facteur** |
| Trois réplicats par condition, côte à côte | **Sous-colonnes (réplicats) par jeu** = 3 |
| Capteur à 1 000 points par seconde, dont on veut 1 point sur 10 | **Garder une ligne sur (décimation)** = 10 |
| Fichier contenant des « * » collés aux nombres douteux | laissez la case des astérisques cochée pour les exclure, décochez-la sinon |

### Coller depuis le presse-papiers : Collage spécial

Pour des données copiées dans un tableur, une page web ou un document, **Édition › Collage spécial…** (Ctrl+Maj+V) ouvre la fenêtre **Collage spécial**, qui offre **Séparateur**, **Première ligne**, **Ignorer les premières lignes**, **Garder une ligne sur**, **Valeurs manquantes**, **Transposer (les lignes deviennent des colonnes)** et **Les valeurs suivies de * sont collées comme exclues**, avec un résumé de ce qui sera collé et un texte modifiable avant le collage. Toutes ces options, et la différence avec le collage direct (Ctrl+V), sont décrites à la section « Collage spécial » du chapitre « Les tables de données ». Elles reprennent, en plus léger, celles de la fenêtre **Importer** : choisissez **Collage spécial** pour un texte que vous venez de copier, **Importer** pour un fichier.

### Fichiers liés et mise à jour

Un **lien** est une table qui se souvient du fichier d'où viennent ses données, de la façon dont elles ont été lues et de la date de modification de ce fichier. Il sert pour un fichier que l'instrument (ou un autre logiciel) réécrit régulièrement : l'analyse et le graphe se mettent à jour d'eux-mêmes.

**Créer un lien.** Cochez **Lier au fichier : le réimporter automatiquement à chaque modification** dans la page **Source** de la fenêtre **Importer**. Deux cas :

- avec **Dans une nouvelle table**, la table entière est liée au fichier (lien « table entière ») : à chaque mise à jour, elle est reconstruite à partir du fichier avec les mêmes options ;
- avec **Insérer dans la table de données**, c'est le rectangle importé qui est lié (lien « insertion »), à la position choisie.

**Feuille › Liens entre feuilles…** ouvre la fenêtre **Liens**, qui liste, pour chaque table liée, son nom, le chemin du fichier et deux boutons. Elle propose aussi un moyen de créer un lien sans passer par la fenêtre **Importer**.

- **Mettre à jour maintenant** : relit tout de suite le fichier lié.
- **Rompre le lien** : supprime le lien ; les données restent dans la table, qui n'est plus mise à jour.
- **Importer et lier un fichier dans la table active…** : choisit un fichier (filtre « Fichiers de données » : csv, txt, tsv, xlsx, xls) et l'importe, avec les options **par défaut**, dans la table affichée, à partir de la ligne 1 et de la colonne 1, puis la lie. Ce bouton n'est actif que si une table est affichée. Pour régler le séparateur, les titres ou les filtres d'un lien, passez par **Fichier › Importer des données…** et la case de lien.
- **Fermer** ferme la fenêtre. Si aucune table n'est liée, la fenêtre l'indique.

**Quand la mise à jour a-t-elle lieu ?** Variance compare la date de modification du fichier lié à celle de la dernière lecture, environ toutes les deux secondes tant que le projet est ouvert. Quand le fichier est plus récent, la table est relue, les analyses qui en dépendent sont recalculées et les graphes redessinés ; la barre d'état affiche « 'nom' updated from … » (ou l'erreur). La mise à jour est une opération d'annulation (« Mettre à jour les données liées »). Un fichier introuvable ou illisible n'efface rien : la barre d'état affiche l'erreur.

> **Attention** : lors d'une mise à jour d'un lien « insertion », le **rectangle importé la fois précédente** (même nombre de lignes et de colonnes, à la même position) est d'abord effacé, puis les données du fichier sont réinsérées à leur position : les valeurs saisies ailleurs dans la table sont conservées, mais une valeur saisie à la main dans ce rectangle disparaît à la prochaine mise à jour. Pour un lien créé avant cette règle, dont la taille n'est pas connue, la première mise à jour efface la table à partir de la position d'insertion (lignes suivantes, colonnes de droite). Si vous voulez retoucher à la main des données venues d'un fichier, rompez le lien (**Rompre le lien**) d'abord.

> **Attention** : le lien enregistre le **chemin** du fichier. Si vous déplacez le projet sur un autre ordinateur ou si vous renommez le dossier du fichier, le lien ne trouve plus rien : mettez-le à jour en rompant le lien et en important de nouveau. **Outils › Vérifier l’export XML…** signale aussi que les liens ne sont pas conservés dans l'export au format d'échange XML.

> **Conseil** : pour suivre un instrument qui écrit un fichier CSV pendant la manipulation, liez la table, gardez le graphe affiché : il se redessine à chaque nouvelle lecture.

---

## Exporter un graphe ou une planche

### Quel format pour quel usage

**Fichier › Exporter › Cette feuille…** (Ctrl+Maj+E, bouton **Exporter** du ruban, bouton **Exporter…** au-dessus d'un graphe ou d'une planche, ou **Exporter…** du menu contextuel) exporte la feuille affichée. Pour un graphe ou une planche, la fenêtre **Exporter** s'ouvre ; pour une table ou des résultats, c'est la fenêtre **Exporter la table** (voir « Exporter des tables et des résultats » plus bas).

La fenêtre propose dix formats, dont cinq vectoriels et cinq matriciels. Un format **vectoriel** décrit le dessin par des traits, des formes et du texte : on peut l'agrandir sans perte et le retoucher dans un logiciel de dessin. Un format **matriciel** (« raster ») est une grille de pixels, figée à une résolution.

| Libellé dans la liste **Format** | Extension | Usage |
|---|---|---|
| **PDF - vectoriel, pour publications** | .pdf | le choix par défaut ; figures d'articles, thèses, envoi à un éditeur, affiches. Le texte reste du texte (polices standard Helvetica, plus Symbol pour les lettres grecques et les signes mathématiques) : rien à incorporer |
| **SVG - vectoriel, pour le web et l’édition** | .svg | pages web, retouche dans un logiciel de dessin vectoriel |
| **EPS - vectoriel, PostScript** | .eps | revues et éditeurs qui exigent du PostScript encapsulé ; texte en polices standard (les caractères hors ASCII sont remplacés par « ? ») |
| **EMF - vectoriel, Microsoft Office** | .emf | insertion dans Word, PowerPoint et autres programmes Office de Windows, où l'image reste vectorielle |
| **WMF - vectoriel, anciens logiciels Windows** | .wmf | anciens programmes Windows ; format plus limité (coordonnées sur 16 bits) |
| **PNG - matriciel, sans perte** | .png | diapositives, pages web, documents ; sans perte, gère la transparence |
| **TIFF - matriciel, pour revues** | .tif | revues qui demandent une image matricielle ; seul format qui offre le modèle **CMJN** et le choix de compression |
| **JPEG - matriciel, photos** | .jpg | à éviter pour les graphes (compression avec perte, qualité fixe de 92 sur 100, halos autour des traits fins) ; réservé aux cas où le format est imposé |
| **BMP - matriciel, bitmap Windows** | .bmp | bitmap Windows 24 bits, sans compression, fichiers volumineux |
| **PCX - matriciel, ancien format** | .pcx | format ancien, 24 bits |

> **Conseil** : pour une publication, exportez en **PDF** (ou en EPS si l'éditeur l'exige) : la figure reste nette à toutes les échelles. Si l'éditeur veut une image matricielle, choisissez **TIFF** ou **PNG** à 300 dpi au moins pour une figure en demi-teintes ou en couleurs, 600 dpi pour un graphe en traits fins (courbes, barres d'erreur) ou contenant du texte. Pour une diapositive ou une page web, **PNG** à 150 ou 300 dpi suffit.

> **Conseil** : gardez toujours le projet .var qui a produit la figure. Une figure exportée ne se modifie pas dans Variance ; pour changer une couleur ou une légende, on rouvre le projet et on exporte de nouveau. Nommez le fichier exporté d'après la figure de l'article (« Figure2.pdf ») et rangez-le à côté du projet.

### Pas à pas : exporter une figure

1. Affichez le graphe ou la planche (une planche assemble plusieurs graphes sur une page : voir le chapitre « Planches, résultats et feuilles de notes »).
2. **Fichier › Exporter › Cette feuille…** (Ctrl+Maj+E). La fenêtre **Exporter** s'ouvre, réglée sur **PDF**, **Couleur (RVB)**, 300 dpi.
3. Choisissez le **Format**, puis les options qui s'affichent (voir ci-dessous).
4. Cliquez **Exporter…**. Un sélecteur de fichier s'ouvre dans le dossier d'export des préférences (**Préférences › Dossiers**, dossier **Exports**), avec le nom de la feuille comme nom de fichier proposé (les caractères interdits dans un nom de fichier sont remplacés) et l'extension du format.
5. Enregistrez. La barre d'état affiche « Exporté : » suivi du chemin et la fenêtre se ferme. En cas d'échec, le message d'erreur est dans la barre d'état et la fenêtre reste ouverte.

**Annuler** ferme sans exporter.

### Les options de la fenêtre Exporter

**Format** : la liste des dix formats ci-dessus. Le texte affiché sur la liste fermée est l'extension en majuscules.

**Résolution (dpi)** : apparaît seulement pour les formats matriciels. Cinq boutons rapides (**72**, **150**, **300**, **600**, **1200**) et un champ numérique (de 36 à 2 400) pour une valeur quelconque. Le défaut est 300.

La résolution fixe le nombre de pixels. Une feuille mesure un certain nombre de points (1 point = 1/72 de pouce) ; le nombre de pixels vaut largeur en points × dpi ÷ 72, arrondi par excès. Une planche A4 en paysage (842 × 595 points) donne, à 300 dpi, environ 3 509 × 2 480 pixels ; à 600 dpi, le double dans chaque direction, soit quatre fois plus de pixels et un fichier nettement plus lourd. Variance borne l'image à 30 000 pixels dans chaque direction. La résolution est aussi écrite dans le fichier (PNG, JPEG, TIFF, BMP, PCX), de sorte qu'un logiciel de mise en page retrouve la taille physique voulue.

**Modèle de couleur** : quatre choix.

- **Couleur (RVB)** : les couleurs de l'écran ; le défaut.
- **Niveaux de gris** : calculés d'après la luminance (0,299 R + 0,587 V + 0,114 B). À essayer avant d'envoyer une figure à un éditeur qui imprime en noir et blanc : deux couleurs distinctes à l'écran peuvent devenir deux gris presque identiques.
- **Monochrome (noir et blanc)** : noir et blanc seulement, sans gris. Pour les formats vectoriels, les remplissages clairs deviennent blancs et tous les autres éléments noirs ; pour les formats matriciels, chaque pixel devient noir ou blanc selon son gris. Les barres, surfaces et symboles pleins colorés ou gris deviennent donc noirs : ce mode ne convient que si votre graphe est déjà dessiné en blanc avec contour.
- **CMJN (TIFF)** : le modèle quadrichromie des imprimeurs. Il n'agit que dans un fichier **TIFF** ; dans tous les autres formats, la figure est écrite en couleur RVB. La conversion est une conversion simple (génération de noir complète), sans profil colorimétrique : si l'éditeur le permet, laissez-le faire la conversion avec ses profils. Un TIFF CMJN n'a pas de transparence : le fond est aplati sur du blanc.

Dans les formats vectoriels, **Niveaux de gris** et **Monochrome** convertissent chaque couleur du dessin (traits, remplissages, textes, images) ; dans les formats matriciels, la conversion s'applique aux pixels.

**Compression TIFF** : apparaît pour le format TIFF. **Aucun** (aucune compression : fichiers énormes), **PackBits** (simple, peu efficace) et **LZW** (sans perte, le plus petit ; défaut et choix usuel).

**Fond transparent** : apparaît pour **PNG**, **TIFF**, **SVG** et **PDF**. Cochée, le fond de la feuille n'est pas dessiné : la figure se superpose à ce qui est derrière elle (couleur d'une diapositive, page web, fond coloré d'une affiche). Les formats EPS, EMF, WMF, JPEG, BMP et PCX n'ont pas la case : ils gardent le fond de la feuille (blanc par défaut). Les modèles **Monochrome** et **CMJN** aplatissent toujours le fond sur du blanc dans un fichier matriciel.

> **Attention** : une figure à fond transparent peut apparaître sur un fond noir dans un visualiseur qui ignore la transparence ; son texte noir devient alors illisible. Vérifiez le résultat dans l'application de destination. Un TIFF en **Niveaux de gris** n'a pas de couche de transparence : les pixels transparents y sont mélangés au blanc.

**Exporter chaque graphe et planche des feuilles liées (un fichier chacun)** : cochée, le bouton **Exporter…** demande un **dossier** (au lieu d'un nom de fichier) et exporte dans ce dossier tous les graphes et planches des **feuilles liées** à la feuille (voir « Les feuilles liées » au chapitre « Planches, résultats et feuilles de notes »), chacun dans un fichier nommé d'après sa feuille (si deux feuilles portent le même nom, la seconde reçoit son numéro), avec le format et les options choisis. La barre d'état annonce « N fichier(s) exporté(s) dans … ».

### Exporter en une fois tous les graphes ou toutes les planches

Le sous-menu **Fichier › Exporter** propose **Tous les graphes…** et **Toutes les planches…** : Variance demande un dossier et y écrit un fichier **PDF** par graphe (ou par planche) des feuilles liées à la feuille active, ou de tout le projet si aucune feuille n'est active. Le nom des fichiers est « nom de la feuille_numéro.pdf » (le numéro interne de la feuille évite les doublons). Ces deux commandes écrivent toujours des PDF en 300 dpi, couleur : pour un autre format ou d'autres options, utilisez la case **Exporter chaque graphe et planche des feuilles liées (un fichier chacun)** de la fenêtre **Exporter**.

### Pièges de l'export de figures

- **Une figure floue.** Un PNG ou un TIFF à 72 ou 96 dpi est flou à l'impression. Exportez à 300 dpi au moins, ou en PDF.
- **Des polices qui changent.** Les formats vectoriels utilisent les polices standard (Helvetica, équivalent d'Arial). Si une revue exige l'incorporation d'autres polices, passez par un export matriciel.
- **Une image trop grande.** Une planche A4 à 1 200 dpi dépasse 14 000 pixels de large : le fichier est lourd et beaucoup de logiciels le refusent. 600 dpi suffisent presque toujours.
- **Une taille qui ne correspond pas à la colonne de la revue.** L'export reprend la taille de la feuille. Réglez la taille du graphe (et le format de page d'une planche) avant d'exporter : voir « Le format de page » au chapitre « Planches, résultats et feuilles de notes ». Les revues demandent souvent une largeur de 85 mm (une colonne) ou 180 mm (deux colonnes).
- **Une lettre grecque remplacée par « ? ».** Dans un EPS, les caractères hors ASCII sont remplacés ; utilisez PDF ou SVG.
- **EMF dans Word.** L'EMF produit est un EMF standard (sans enregistrements EMF+) ; les transparences sont mélangées au blanc et les images deviennent des bitmaps 24 bits. Si le rendu vous déçoit, insérez un PNG à 300 dpi.

---

## Exporter des tables et des résultats

### Exporter une table de données ou des résultats

Sur une **table de données** ou une feuille de **résultats**, **Fichier › Exporter › Cette feuille…** (Ctrl+Maj+E, bouton **Exporter** du ruban, ou bouton **Exporter…** de la feuille de résultats) ouvre la fenêtre **Exporter la table**. Choisissez-y le **Format** et les réglages du fichier, contrôlez l'**Aperçu (premières lignes)**, qui en montre les huit premières lignes, puis cliquez **Exporter…** : un sélecteur de fichier demande où l'enregistrer, et propose le nom de la feuille. **Annuler** referme la fenêtre sans rien écrire.

| **Format** | Table de données | Résultats |
|---|---|---|
| **CSV (séparateur virgule)**, proposé à l'ouverture | texte séparé par des virgules | les onglets, séparés par des virgules |
| **CSV (séparateur point-virgule)** | texte séparé par des points-virgules | les onglets, séparés par des points-virgules |
| **Texte séparé par tabulations (.txt)** | texte séparé par des tabulations | les onglets, séparés par des tabulations |
| **XML (.xml)** | fichier d'échange XML contenant cette table | XML simple : un élément par onglet et par ligne, avec les valeurs affichées |
| **HTML (.html)** | page HTML avec la table (valeurs comme dans l'export tabulé) | page HTML |

La fenêtre ne montre que les réglages qui s'appliquent au format choisi :

- **Séparateur décimal** (formats texte, et HTML pour une table) : **Point (.)** ou **Virgule (,)**. Le choix proposé suit **Préférences › Enregistrement et impression › Séparateur décimal (copie et export)** : la virgule sur un système francophone/européen, ou si vous l'y avez forcée. Avec la virgule, le format **CSV (séparateur virgule)** sépare les champs par des **points-virgules** (la convention des tableurs en français) ; le fichier texte reste tabulé ;
- pour une table de données en format texte : les cases **Inclure les titres de colonnes** et **Inclure la colonne des titres de lignes** (cochées), et **Valeurs exclues** : « Nombre suivi de * » (au départ), « Nombre seul » ou « Cellule vide » ;
- pour des résultats en format texte : **Onglets** : « Tous les onglets de résultats » (au départ) ou « Onglet actif seulement », et la case **Ajouter les tableaux de résultats des analyses** (cochée) ;
- **Fins de ligne** (formats texte) : **LF (Unix / macOS)** ou **CRLF (Windows / Excel)**, ce dernier étant proposé sous Windows.

**Table de données en CSV ou en texte.** Le fichier contient :

- une ligne de titres, si **Inclure les titres de colonnes** est cochée : le titre de la colonne X, « titre error » pour une colonne d'erreur des X, le titre de chaque jeu de données ; quand un jeu de données a plusieurs sous-colonnes (réplicats), les colonnes s'appellent « jeu:sous-colonne » (par exemple « Témoin:1 », « Témoin:2 », ou le titre de la sous-colonne s'il existe) ; la colonne des libellés de lignes a un titre vide ;
- une ligne par ligne utilisée de la table ;
- les nombres écrits avec leur précision complète (et non avec le nombre de décimales affiché), avec le séparateur décimal choisi ;
- les cellules vides laissées vides ;
- les valeurs **exclues** suivies d'un astérisque (« 12.5* ») tant que « Nombre suivi de * » est choisi, ce qui permet de les ré-importer comme exclues (case **Les valeurs suivies d’un astérisque (12*) sont importées comme exclues** de la fenêtre **Importer**) ;
- les textes entre guillemets quand ils contiennent le séparateur, un guillemet ou un retour à la ligne.

**Résultats en CSV ou en texte.** Chaque onglet de résultats est écrit l'un après l'autre : une ligne avec le nom de l'onglet, une ligne de titres de colonnes (première cellule vide), les lignes de l'onglet avec leur libellé en première colonne, puis une ligne vide. Les nombres sont ceux **affichés**, avec le nombre de chiffres et le style de P réglés dans la feuille (voir « Le format des nombres » au chapitre « Planches, résultats et feuilles de notes »), et le séparateur décimal choisi.

**Résultats en HTML.** Un document HTML autonome (UTF-8, style sobre) : un titre avec le nom de la feuille, puis, pour chaque onglet, un sous-titre et un tableau avec bordures. Les lignes d'en-tête de section sont en gras et les nombres gardent le point décimal. On l'ouvre dans un navigateur ou on le glisse dans Word, où le tableau reste modifiable. C'est la meilleure façon d'emporter les résultats d'une analyse sous une forme mise en page.

> **Conseil** : l'export texte (CSV, TXT) d'une feuille de résultats écrit les **onglets de résultats**, puis, tant que **Ajouter les tableaux de résultats des analyses** est cochée, ses **tables de sortie** (valeurs ajustées, résidus, coordonnées de courbes… : voir « Les tables de sortie » au chapitre « Planches, résultats et feuilles de notes »), chacune précédée de son nom. Les exports HTML et XML ne contiennent que les onglets.

### Exporter une table en fichier d'échange XML

Le format **XML (.xml)** appliqué à une table de données écrit un fichier d'échange XML qui contient cette table (avec sa feuille de notes liée, le cas échéant) ; Variance lit les fichiers .pzfx mais ne les écrit pas. Pour exporter **toutes les tables du projet** en XML, utilisez un script : `ExportTable fichier.xml All` (voir « Les scripts »). Les analyses, les graphes, les planches, les notes autocollantes, les fichiers joints, les équations personnalisées et les liens ne sont pas conservés dans ce format : **Outils › Vérifier l’export XML…** les énumère pour le projet ouvert (« Tout ce projet peut être exporté au format d’échange XML. » si rien ne se perd).

### Exporter une feuille de notes

Sur une feuille de notes, **Fichier › Exporter › Cette feuille…** ouvre un sélecteur avec trois filtres : texte avec sections `<Info>` et `<Notes>` (.txt, relisible par **Importer du texte…** et par la page **Notes** de la fenêtre **Importer**), **PDF** et document **Word** (.docx). Voir « Importer des notes » au chapitre « Planches, résultats et feuilles de notes ».

### Obtenir un PDF d'une table ou de résultats

L'interface n'exporte pas une table de données ou des résultats en PDF par **Exporter…** : pour obtenir une version PDF mise en page, utilisez **Fichier › Imprimer en PDF…** (voir « Imprimer et créer un PDF »), ou la commande `variance-cli export` (voir « L'outil en ligne de commande : variance-cli »), qui accepte toutes les feuilles.

---

## Vérifier un résultat dans R

Un relecteur, un co-auteur ou vous-même pouvez vouloir confirmer un résultat avec un autre logiciel. Le bouton **Vérifier dans R…** de la feuille de résultats exporte tout ce qu'il faut pour refaire l'analyse dans R, le logiciel libre de statistiques : les données analysées et un script commenté qui refait le calcul avec les mêmes options, puis met chaque résultat de R à côté de celui de Variance. Il n'est pas nécessaire de connaître R : le script s'exécute tel quel et chaque étape y est expliquée.

### Exporter le script et les données

1. Ouvrez la feuille de résultats à vérifier.
2. Cliquez sur **Vérifier dans R…**, dans la barre de titre de la feuille, à droite d'**Exporter…**.
3. Dans la fenêtre, **Langue du script** choisit la langue des commentaires (anglais par défaut ; Variance mémorise votre choix). Trois modes sont proposés : **Exécuter dans R** (détecte R localement, lance le script en arrière-plan et affiche le tableau comparatif dans Variance), **Ouvrir dans R / RStudio** (écrit les fichiers dans un dossier temporaire et ouvre le script `.R` dans votre éditeur R) ou **Enregistrer script et données…** (enregistre le script `.R` et le `.csv` dans le dossier de votre choix).

Variance écrit le **script** (`.R`) et le **fichier de données** de même nom avec l'extension `.csv`. Les libellés des résultats correspondent à ceux de l'interface. Après la comparaison, le script utilise `sessionInfo()` pour indiquer la version de R et celles des paquets chargés pendant l'exécution. Si vous lancez le script depuis Variance, ces informations apparaissent dans l'onglet **Sortie R**.

Si la feuille de résultats est verrouillée ou utilise une option non exportable, Variance affiche une explication claire avant tout enregistrement.

### Le fichier de données

Le fichier contient les valeurs **telles que l'analyse les a utilisées** :

- seulement les jeux de données analysés (pour une comparaison de deux groupes, les deux colonnes A et B comparées) ;
- les valeurs **exclues** n'y figurent pas (cellules vides) ;
- les nombres écrits avec toute leur précision, pour que R calcule sur exactement les mêmes valeurs ;
- encodage UTF-8 avec une marque d'ordre des octets, pour que les tableurs affichent correctement les accents ; lorsque **Préférences › Enregistrement et impression › Séparateur décimal (copie et export)** utilise la virgule décimale, les nombres prennent la virgule et le point-virgule comme séparateur (le script lit alors le fichier avec `read.csv2`).

Sa disposition dépend du type de table :

| Table analysée | Contenu du fichier |
|---|---|
| Un facteur (statistiques descriptives, deux groupes, un échantillon, ANOVA à un facteur, matrice de corrélation) | une colonne par jeu de données, une ligne par ligne de la table ; les sujets d'un plan apparié restent sur la même ligne |
| XY (corrélation, régression linéaire) | la colonne X, puis les Y de chaque jeu de données, une colonne par réplicat (« Titre [1] », « Titre [2] »…) |
| Deux facteurs (ANOVA à deux facteurs) | une ligne par valeur : `Row` (niveau du facteur des lignes), `Column` (jeu de données), `Value` |
| Contingence | la table des effectifs, avec le nom des lignes en première colonne |
| Survie | une ligne par sujet : `Time`, `Event` (1 événement, 0 censure), `Group` |

> **Attention** : le fichier de données contient les valeurs analysées. Traitez-le avec les mêmes précautions que vos données (données de patients, données non publiées) avant de l'envoyer.

### Ce que fait le script

Le script commence par un en-tête : analyse, feuille de résultats, fichier de données, mode d'emploi, paquets nécessaires et chapitre de ce guide qui décrit les méthodes. Viennent ensuite des sections numérotées :

1. **Lecture des données.** Le fichier est cherché dans le dossier du script, puis dans le dossier de travail de R.
2. **Préparation** : les groupes comparés, les paires d'un plan apparié, les logarithmes d'une analyse sur les logarithmes, les points de chaque série…
3. **Les calculs**, avec les fonctions de R elles-mêmes et les options qui correspondent aux choix faits dans Variance : `t.test`, `wilcox.test`, `ks.test`, `aov`, `oneway.test`, `kruskal.test`, `friedman.test`, `lm` et `drop1` (sommes des carrés de type III), `cor.test`, `fisher.test`, `chisq.test`, `prop.trend.test`, `survfit` et `survdiff`… Chaque étape affiche la sortie habituelle de R.
4. **La comparaison avec Variance** (voir ci-dessous).

Quand Variance applique une méthode que R ne propose pas, ou qu'il calcule autrement par défaut, le script écrit la formule documentée dans ce guide, avec les fonctions de base de R, et un commentaire l'explique. C'est le cas de l'intervalle de Hodges-Lehmann par les statistiques d'ordre, de la P de Kolmogorov-Smirnov avec la correction de Stephens, de la P du test F des variances, de la P de Spearman par l'approximation de Student, de la médiane de survie au début d'un plateau à 50 %, du test de Gehan-Breslow-Wilcoxon, des comparaisons après une ANOVA à deux facteurs (moyennes brutes des cases), des lois de Dunnett et de Dunnett T3 (intégrées numériquement), et des corrections de Holm-Šídák et de Benjamini, Krieger et Yekutieli.

R seul suffit (version 4.2 ou plus récente), avec deux exceptions signalées dans l'en-tête : le paquet **survival**, fourni avec R, pour l'analyse de survie, et le paquet **lme4** pour le modèle mixte d'une ANOVA à mesures répétées (utilisé quand des valeurs manquent, ou quand cette méthode est choisie ; à installer une fois avec `install.packages("lme4")`).

### Exécuter le script

1. Gardez le script et le fichier de données dans le même dossier.
2. Dans **RStudio** : ouvrez le script et cliquez sur **Source**. Dans la console de R : `source("chemin/vers/le/script.R")`. En ligne de commande : `Rscript "script.R"`.
3. Lisez la sortie : les résultats de R étape par étape, puis le tableau « Comparaison avec Variance ».

### Lire la comparaison avec Variance

Les valeurs que Variance affichait au moment de l'export sont copiées dans le script. La fonction `check()` met chacune à côté de la valeur calculée par R, dans un tableau à quatre colonnes : **Grandeur** (le libellé de la ligne de résultats de Variance), **Variance**, **R** et **Accord** (« oui » ou « NON »). La dernière ligne de la sortie conclut : « R et Variance concordent sur toutes les valeurs comparées (n valeurs). », ou donne le nombre de valeurs qui diffèrent.

Deux valeurs concordent quand :

- leur écart relatif est inférieur à un millionième ;
- pour une valeur P, l'écart absolu est inférieur à 1e-14 (Variance n'affiche pas les chiffres de P aussi petites) ;
- pour une grandeur nulle (la différence de deux moyennes égales, par exemple), l'écart est inférieur à 1e-12 erreur type, la trace que laissent les arrondis ;
- une case vide dans Variance (valeur non calculable) correspond à NA, NaN ou une valeur infinie dans R.

Quelques résultats ont une tolérance plus large, indiquée dans le script, parce que la fonction de R est moins précise que le calcul de Variance : `ptukey()` et `qtukey()`, que R documente comme précises à environ 4 décimales (tests de Tukey, de Newman-Keuls et de Games-Howell : 1e-4 sur les P, un dix-millième de la demi-largeur sur les bornes des intervalles) ; le modèle mixte, dont lme4 optimise numériquement la vraisemblance (écart relatif de 1e-4) ; les lois de Dunnett intégrées numériquement (1e-5).

> **Conseil** : si une ligne indique « NON », vérifiez d'abord que le script et le fichier de données viennent du même export, et que les données n'ont pas été modifiées depuis : le script contient les valeurs de Variance au moment de l'export. Recalculez au besoin la feuille et exportez de nouveau.

### Ce qui est couvert

L'export couvre **l'ensemble des 61 analyses de Variance**, avec leurs options :

- **Décrire et explorer** : statistiques descriptives, statistiques par ligne, corrélation (Pearson/Spearman/Kendall), corrélation partielle, distribution de fréquences, tests de normalité, observé vs attendu, lissage, dérivée et intégrale, aire sous la courbe, ACP, valeurs P multiples (FDR) ;
- **Comparer des groupes** : comparaisons de deux groupes, tests à un échantillon, ANOVA à un, deux et trois facteurs (ordinaire, Welch/Brown-Forsythe, mesures répétées, modèles mixtes REML y compris pentes aléatoires et structures de covariance AR(1)/diagonale/non structurée, Kruskal-Wallis, Friedman et comparaisons multiples), tests t ligne par ligne, test t et ANOVA emboîtés, tables de contingence, McNemar, équivalence et non-infériorité, ANCOVA, tendance de Jonckheere-Terpstra, Q de Cochran et tables 2×2 stratifiées (CMH) ;
- **Accord et diagnostic** : kappas de Cohen et de Fleiss, ICC, concordance de Lin, Bland-Altman, alpha de Cronbach et oméga de McDonald, courbes ROC et comparaison de DeLong ;
- **Courbes et régression** : régressions linéaires simple et multiple, régression non linéaire (les 104 équations intégrées et les équations personnalisées), interpolation sur courbe étalon, régressions logistiques simple et multiple, régressions de Poisson et binomiale négative, régressions de Deming et de Passing-Bablok, modèle de Cox, splines de lissage et LOWESS, tracé de fonction ;
- **Survie, clustering, traitement et simulation** : courbes de survie de Kaplan-Meier, classification hiérarchique, k-means, toutes les transformations/remodelages de tables et toutes les simulations aléatoires et de Monte Carlo.

Les paquets R optionnels ne sont chargés que lorsque le modèle choisi en a besoin (`survival` / `MASS` pour la survie et Cox, `lme4` pour les modèles mixtes et pentes aléatoires, `nlme` pour les structures de covariance AR(1)/diagonale/non structurée). Une feuille de résultats verrouillée doit être déverrouillée avant vérification dans R car ses résultats peuvent ne plus correspondre aux données.

Les tests automatisés de Variance exportent des centaines d'analyses générées sur l'ensemble des 61 analyses avec toutes leurs options, exécutent les scripts dans R et exigent que chaque valeur comparée concorde, en français comme en anglais, avec le point ou la virgule décimale.

---

## Vérifier un résultat dans Python

Si vous ou un collaborateur préférez Python à R, le bouton **Vérifier dans Python…** des feuilles de résultats prises en charge exporte les données analysées (`.csv`) et un script Python autonome commenté (`.py`) utilisant **NumPy** et **SciPy**, qui refait l'analyse avec les mêmes options et compare chaque résultat à celui de Variance.

### Exécuter ou exporter le script

1. Ouvrez une feuille de résultats prise en charge et cliquez sur **Vérifier dans Python…** dans sa barre de titre (à côté de **Vérifier dans R…**).
2. Choisissez **Langue du script** (anglais ou français) pour les commentaires du script `.py`.
3. Choisissez l'un des trois modes :
   - **Exécuter dans Python** : détecte automatiquement votre interpréteur Python 3 (`VARIANCE_PYTHON`, `PATH` ou dossiers système standards), exécute le script en arrière-plan et affiche directement dans Variance le tableau **Comparaison**, la **Sortie Python** brute et le verdict d'accord ;
   - **Ouvrir le script .py** : écrit le script `.py` et le `.csv` associé dans un dossier temporaire et ouvre le script dans votre éditeur par défaut ;
   - **Enregistrer script et données…** : enregistre les deux fichiers dans le dossier de votre choix pour l'archivage ou le matériel supplémentaire d'une publication.

L'exécution du script requiert **Python 3** avec **NumPy** et **SciPy** 1.9 ou plus récent (`pip install numpy scipy`) ; avec un SciPy plus ancien, le script s'arrête aussitôt en le signalant. En fin d'exécution, le script affiche les versions de Python, NumPy et SciPy en plus du tableau de comparaison.

### Ce qui est couvert

**Vérifier dans Python…** couvre **l'ensemble des 61 analyses** de Variance :

- **Décrire et explorer** : statistiques descriptives, tests de normalité, statistiques par ligne, distribution de fréquences, effectifs observés vs attendus, lissage / dérivée / intégrale, détection des valeurs aberrantes (ROUT et Grubbs), aire sous la courbe, analyse en composantes principales (ACP), classification hiérarchique, *k*-moyennes ;
- **Comparer des groupes** : comparaisons de deux groupes (test *t*, Welch, Mann-Whitney, *t* apparié, Wilcoxon), tests à un échantillon, ANOVA à un facteur (ordinaire, Welch/Brown-Forsythe, Kruskal-Wallis, mesures répétées, Friedman et comparaisons multiples), ANOVA à deux facteurs (ordinaire avec comparaisons multiples), ANOVA à trois facteurs (ordinaire et modèle mixte REML apparié), tests *t* ligne par ligne, liste de valeurs P (FDR), test *t* emboîté, ANOVA emboîtée, tables de contingence, test de McNemar, équivalence et non-infériorité, ANCOVA, tendance de Jonckheere-Terpstra, Q de Cochran et tables 2×2 stratifiées (CMH) ;
- **Accord et diagnostic** : kappas de Cohen et de Fleiss, ICC, concordance de Lin, Bland-Altman, alpha de Cronbach et oméga de McDonald, courbes ROC et comparaison de DeLong ;
- **Courbes, régression et survie** : corrélation (Pearson / Spearman/Kendall), corrélation partielle, régression linéaire simple, régression linéaire multiple (MCO, Poisson et binomiale négative), régression de Deming, régression de Passing-Bablok, régressions logistiques simple et multiple, régression de Cox (Efron/Breslow, indice C de Harrell, résidus de Schoenfeld), régression non linéaire et interpolation sur courbe étalon (équations intégrées et personnalisées explicites, implicites ou différentielles, intervalles de confiance asymptotiques ou par profil de vraisemblance), splines / LOWESS, tracé de fonction, courbes de survie (Kaplan-Meier, log-rank, Gehan-Breslow-Wilcoxon, rapports de risque) ;
- **Traiter et simuler** : transformation (standard, pharmacologique et expressions personnalisées), transformation des concentrations (X), normalisation, ligne de base et calcul entre colonnes, fraction du total, réduction des lignes, transposition, extraction et réarrangement, filtrage et calcul de variables, simulation XY, simulation de groupes, simulation d'une table 2×2 et simulation Monte Carlo.

> **Conseil** : quelques options spécialisées ne peuvent pas être reproduites fidèlement avec `NumPy` et `SciPy` seuls, notamment le modèle mixte (REML) des mesures répétées à un facteur, l'ANOVA à deux facteurs à mesures répétées, les données saisies en moyenne, SD et N (les scripts ont besoin des valeurs individuelles) et, en régression non linéaire, les ajustements robuste et de Poisson, la pondération `1/SD²` et l'élimination des valeurs aberrantes (ROUT). Dans ces cas, Variance renvoie un message clair orientant vers **Vérifier dans R…**. Les feuilles de résultats verrouillées doivent aussi être déverrouillées au préalable.

Comme pour **Vérifier dans R…**, les tests d'intégration automatisés de Variance génèrent des milliers de cas aléatoires sur les 61 analyses (en français et en anglais, avec point ou virgule décimale), les exécutent dans Python (`NumPy`/`SciPy`) et vérifient la concordance de toutes les valeurs comparées.

---

## Copier vers un autre logiciel : le bouton Copier

Le groupe **Sortie** du ruban se termine par trois petits boutons : **Exporter vers PowerPoint**, **Exporter vers Word** et **Copier**. Le bouton **Copier** copie **toute la feuille** affichée dans le presse-papiers, quelle que soit la sélection :

- **graphe ou planche** : sous Windows, un métafichier vectoriel **Enhanced Metafile (EMF)** (préféré par Word, PowerPoint et les éditeurs vectoriels) et une image **PNG/bitmap à 300 dpi** (pour les navigateurs et logiciels matriciels) sont placés ensemble dans le presse-papiers ; sous macOS et Linux, une image à 300 dpi est copiée ;
- **table de données** : le texte de toute la table, séparé par des tabulations, avec la ligne de titres (comme l'export en texte, valeurs exclues suivies d'un astérisque) ; collez-le dans un tableur ou un document ;
- **résultats** : l'onglet affiché (page de résultats ou table de sortie), séparé par des tabulations ;
- **feuille de notes** : les constantes (nom, tabulation, valeur) puis les notes.

Pour le texte, la barre d'état confirme « Feuille copiée dans le presse-papiers : collez-la dans un tableur ou un document ». Le séparateur décimal suit **Préférences › Enregistrement et impression › Séparateur décimal (copie et export)** (réglage régional du système par défaut). Une feuille vide répond « Rien à copier sur cette feuille ».

Ce bouton est différent de **Édition › Copier** (Ctrl+C), qui copie la **sélection** : les cellules sélectionnées d'une table (voir « Copier, couper et coller » au chapitre « Les tables de données »), l'onglet d'une feuille de résultats, ou, sur un graphe ou une planche, les **objets** sélectionnés (textes, formes, images…) pour les coller dans un autre graphe ou une autre planche. Un graphe sélectionné sur une planche est copié comme image, et un graphe ou une planche sans objet sélectionné aussi.

> **Attention** : l'image copiée est un instantané : si vous modifiez ensuite le graphe, l'image déjà collée ne change pas. Elle n'est pas liée au projet. Pour la refaire, gardez le projet.

---

## Envoyer vers Word ou PowerPoint

**Fichier › Exporter › Vers Word** (Ctrl+Maj+W) et **Fichier › Exporter › Vers PowerPoint** (Ctrl+Maj+P), ou les boutons du groupe **Sortie** du ruban, ouvrent la fenêtre d'options **Exporter vers Word (.docx)** / **Exporter vers PowerPoint (.pptx)**. Vous pouvez y choisir les feuilles incluses (feuille active, famille liée, sélection, tous les graphes et planches, ou projet entier), le format des figures (**PNG** à 150/300/600 dpi avec fond transparent optionnel, ou **EMF vectoriel** pour Microsoft Office), et la mise en page (A4/Lettre US, portrait/paysage, largeur de figure, sauts de page, titres pour Word ; format 16:9/4:3, titres, lignes par diapositive pour PowerPoint).

1. Choisissez **Fichier › Exporter › Vers Word** (Ctrl+Maj+W) ou **Vers PowerPoint** (Ctrl+Maj+P).
2. Réglez les feuilles à inclure, le format des figures et les options de mise en page.
3. Cliquez sur **Créer et ouvrir** pour créer un document temporaire et l'ouvrir immédiatement, ou sur **Enregistrer sous…** pour enregistrer le fichier `.docx` ou `.pptx` à l'emplacement de votre choix.

**Ce que le document contient.**

| Feuille | Dans Word (.docx) | Dans PowerPoint (.pptx) |
|---|---|---|
| Graphe, planche | une légende (le nom de la feuille) et l'image à 300 dpi ; une image plus large que la colonne de texte est réduite | une diapositive par image |
| Table de données | une légende et la table entière (titres compris) en tableau Word modifiable | le tableau, réparti sur autant de diapositives que nécessaire |
| Résultats | un tableau par onglet de résultats, précédé de « nom - onglet » | idem, sur plusieurs diapositives |
| Feuille de notes | la table des constantes, puis les notes avec leur mise en forme (gras, italique, liens…) | idem |

Les documents sont des paquets Office Open XML standard, lisibles par Microsoft Office, LibreOffice et Google Docs. Ils ne sont pas liés au projet : ce sont des copies.

> **Conseil** : pour un rapport de plusieurs figures, assemblez-les d'abord sur une planche et envoyez la planche, ou copiez chaque graphe avec **Copier** et collez-le dans votre document. **Exporter vers Word** crée un nouveau document à chaque envoi.

> **Attention** : les graphes sont envoyés comme des images (non modifiables) et les options de mise en page Word et PowerPoint (modèle, taille d'image) ne sont pas réglables. Si une image n'a pas la bonne taille, redimensionnez-la dans Word ou PowerPoint, ou réglez la taille de la feuille dans Variance avant l'envoi.

---

## Envoyer par e-mail

**Fichier › Courriel** propose **Projet**, **Feuilles liées** et **Feuille active** ; le groupe **Sortie** du ruban a un bouton e-mail avec **Envoyer la feuille (PDF) par e-mail…** et **Envoyer le projet par e-mail…** ; le menu **Feuilles liées** a **Courriel**.

- **Feuille active** : la feuille affichée (graphe, planche, table, résultats, feuille de notes), en **PDF** (mise en page comme à l'impression : voir « Imprimer et créer un PDF ») ;
- **Feuilles liées** : un projet réduit aux feuilles liées à la feuille active, au format **.var** ;
- **Projet** : une copie du projet entier, au format **.var**.

Variance écrit le fichier dans le dossier temporaire (sous-dossier « Variance »), ouvre un **nouveau message** dans le programme de messagerie par défaut (objet = nom du fichier, texte « Please find attached … ») et **affiche le fichier dans l'explorateur de fichiers**, prêt à être glissé dans le message. La barre d'état dit « Nouveau message prêt : joignez » suivi du chemin.

> **Attention** : Variance ne peut pas joindre le fichier lui-même : un lien `mailto:` ne transporte pas de pièce jointe. Vous devez **glisser le fichier** de l'explorateur vers le message, ou l'attacher avec le bouton de pièce jointe de votre messagerie. Un message sans pièce jointe n'est pas une erreur de Variance : vérifiez avant d'envoyer. Si aucun programme de messagerie n'est défini, le système peut ne rien ouvrir ; le fichier reste alors dans le dossier temporaire.

> **Conseil** : **Projet** et **Feuilles liées** envoient l'état courant du projet en mémoire, avec les modifications non enregistrées. Un projet contient aussi ses données : n'envoyez pas de données de patients par un canal non protégé.

---

## Imprimer et créer un PDF

### La fenêtre Imprimer

**Fichier › Imprimer…** (Ctrl+P, ou le bouton d'impression du groupe **Sortie** du ruban) ouvre la fenêtre **Imprimer**. **Fichier › Imprimer en PDF…** ouvre la même fenêtre avec **Un fichier PDF** déjà choisi, et **Feuille › Feuilles liées › Imprimer** la règle sur les feuilles liées.

**Imprimer** :

- **La feuille active** : la feuille affichée ;
- **La feuille et ses feuilles liées** : la feuille et toutes celles qui lui sont liées (voir « Les feuilles liées » au chapitre « Planches, résultats et feuilles de notes ») ;
- **Les N feuilles sélectionnées dans le navigateur** : visible quand plusieurs feuilles sont sélectionnées dans le navigateur (voir « Sélectionner plusieurs feuilles » au chapitre « L'interface ») ; c'est le choix proposé d'office dans ce cas ;
- **Chaque graphe et planche** ;
- **Tout le projet**.

Sous les choix, une ligne grisée donne « N feuille(s) » : le nombre de feuilles qui seront imprimées. S'il n'y a pas de feuille active, les deux premiers choix sont grisés et **Tout le projet** est proposé d'office.

**Vers** (où imprimer) :

- **L’imprimante** : le bouton d'action s'appelle **Imprimer** ;
- **Un fichier PDF** : le bouton s'appelle **Enregistrer en PDF…** ; il demande un nom de fichier (dossier d'export des préférences ; nom proposé : le nom de la feuille si une seule feuille est imprimée, sinon « Variance.pdf »). La barre d'état affiche « PDF enregistré : » suivi du chemin.

Le bouton **Imprimante…** de la fenêtre (comme **Fichier › Imprimante…** et le bouton de mise en page du groupe **Sortie** du ruban) ouvre les réglages d'imprimantes du système (sous Windows, la fenêtre des imprimantes). **Annuler** ferme.

### Ce qui est imprimé

Toutes les feuilles choisies sont mises en pages et assemblées en **un seul document PDF** ; c'est ce PDF qui est envoyé à l'imprimante ou enregistré.

- **Graphe** : sur une page A4 (portrait, ou paysage si le graphe est nettement plus large que haut), avec le nom de la feuille en haut et un numéro de page. Le graphe est **réduit** pour tenir dans la page avec ses marges, jamais agrandi.
- **Planche** : une page, à la taille et dans l'orientation de la planche (voir « Le format de page » au chapitre « Planches, résultats et feuilles de notes »), sans en-tête ajouté. C'est le bon choix pour une figure composée.
- **Table de données, résultats** : une table paginée en A4, avec titre, ligne de titres répétée en haut de chaque page, lignes alternées en gris clair et numéro de page. Chaque onglet de résultats devient un tableau.
- **Feuille de notes** : la table des constantes, puis les notes avec leur mise en forme.

### Imprimer sur papier : comment ça marche

Variance écrit le PDF dans le dossier temporaire, puis le confie au programme associé aux fichiers PDF du système avec la commande « Imprimer » (sous Windows), ou à la commande `lp` (macOS, Linux). Il n'y a pas de boîte de dialogue d'imprimante dans Variance : l'impression part vers l'**imprimante par défaut** du système. La barre d'état annonce « Envoyé à l’imprimante » suivi du chemin du PDF temporaire.

> **Attention** : l'impression sur papier suppose qu'un lecteur de PDF capable d'imprimer est installé et associé aux fichiers PDF. Si rien ne sort, créez d'abord un PDF (**Vers** : **Un fichier PDF**), ouvrez-le avec votre lecteur et imprimez-le de là : vous pourrez alors choisir l'imprimante, le nombre de copies et le recto verso.

> **Conseil** : pour voir ce que donnera l'impression sans gaspiller de papier, enregistrez un PDF et regardez-le.

> **Conseil** : pour une figure de publication, préférez **Fichier › Exporter › Cette feuille…** (PDF vectoriel, sans en-tête ni numéro de page ajoutés). **Imprimer** sert à relire ou à archiver.

---

## Les scripts

### À quoi servent les scripts

Un **script** est un petit programme, écrit en texte, qui enchaîne des commandes que vous feriez à la main : aller sur une feuille, importer un fichier, recalculer, relever une valeur dans les résultats, exporter un graphe. Il sert à répéter la même opération sur cinquante fichiers, à relancer une simulation cent fois en notant un résultat à chaque tour (méthode de Monte-Carlo), à produire toutes les figures d'un projet dans plusieurs formats, ou à mettre à jour un projet à l'ouverture.

Les scripts sont des fichiers **.vrs** (l'extension .txt est aussi acceptée à l'ouverture), qui peuvent aussi être **enregistrés dans le projet** et s'exécuter **automatiquement à l'ouverture ou à la fermeture** du projet. Le langage est volontairement simple : une commande par ligne, sans variables ni tests.

### Le langage : règles générales

- **Une commande par ligne**, avec ses arguments séparés par des **virgules** et/ou des **espaces** : `Import donnees.csv, 1, 1` équivaut à `Import donnees.csv 1 1`. Entourez de guillemets un argument qui contient des espaces ou des virgules : `SetPath "C:\mes données"`.
- Les **noms de commandes** ne tiennent pas compte des majuscules : `GoTo`, `goto` et `GOTO` sont identiques.
- **Commentaires** : `//` jusqu'à la fin de la ligne, `/* … */` sur une ou plusieurs lignes. Un `//` entre guillemets est du texte, pas un commentaire.
- **Boucles** : `ForEach n` … `Next` répète le bloc *n* fois ; `ForEach motif` … `Next` répète le bloc pour chaque fichier du dossier de travail dont le nom correspond au motif (`*.csv`, `essai_??.txt` ; `*` remplace une suite de caractères, `?` un caractère, sans tenir compte des majuscules ; les fichiers sont pris dans l'ordre alphabétique) ; `ForEachSheet` … `Next` répète le bloc pour chaque feuille de la section courante (celle du dernier `GoTo`, **D** au départ). Les boucles se **combinent** (une boucle dans une boucle).
- **Substitutions** : dans les arguments, `%N` (ou `%n`) est le numéro de l'itération (à partir de 1) ; `%F` le nom du fichier de l'itération, sans dossier ni extension (boucle `ForEach motif`) ; `%X` son extension, sans le point ; `%S` le nom de la feuille active. Ces codes sont remplacés partout, y compris entre guillemets : écrivez « 50% » avec prudence (« %S » ou « %N » collés après un pourcentage seraient remplacés).
- **Chemins** : un chemin relatif part du **dossier de travail**, qui est : le dossier changé par `SetPath` ; sinon, si le script est lancé depuis la fenêtre **Script**, le dossier du fichier de script (ou, à défaut, celui du projet ouvert, ou le dossier temporaire du système) ; pour un script enregistré dans un projet et lancé automatiquement, le dossier du projet ; pour `variance-cli run`, le dossier du fichier de script.
- **Feuilles** : on désigne une feuille par sa **section** (D = données, I = informations, R = résultats, G = graphes, L = planches) et son **numéro** (dans l'ordre du navigateur, à partir de 1) ou son **nom**.
- **Erreurs** : le script s'arrête à la première erreur, avec un message « line N: … » (numéro de ligne). Ce qui a déjà été fait reste dans le projet (rien n'est enregistré automatiquement). Une commande inconnue donne « unknown command 'xxx' ».

### La fenêtre Script

**Outils › Scripts › Éditeur de scripts…** ouvre la fenêtre **Script** (vide). **Outils › Scripts › Exécuter un fichier script…** choisit d'abord un fichier .vrs ou .txt (dossier des scripts des préférences, **Préférences › Dossiers**, dossier **Scripts**) et l'ouvre dans la même fenêtre.

Les boutons de la barre du haut :

- **▶ Exécuter** : exécute le texte de l'éditeur. Le **Journal** (en bas) affiche les messages du script (« Printed … », « Document created: … »), puis « Terminé : N commande(s) » ; en cas d'erreur, « Erreur : line N: … ».
- **Ouvrir…** : charge un fichier de script dans l'éditeur.
- **Enregistrer…** : enregistre le texte de l'éditeur dans un fichier **.vrs** (« script.vrs » proposé).
- **Stocker dans le projet** : enregistre le texte de l'éditeur parmi les scripts du projet ; pour un script chargé depuis le projet, le bouton devient **Mettre à jour dans le projet** (mise à jour de ce script) et **Stocker comme nouveau** en crée un nouveau (voir ci-dessous).
- **Scripts du projet** : menu des scripts enregistrés dans le projet ; un clic sur un nom charge le script dans l'éditeur (avec ses cases d'exécution automatique) ; le bouton **✖** à côté le retire du projet.
- **Exemples** : deux exemples à adapter, **Simulation de Monte-Carlo** et **Importer des fichiers en série**.

Sous les boutons, la ligne « Une fois stocké dans le projet, exécuter automatiquement : » offre les cases **à l’ouverture du projet** et **à sa fermeture**, puis l'éditeur de texte à chasse fixe.

### Scripts enregistrés dans le projet

**Stocker dans le projet** copie le texte de l'éditeur dans le projet, sous le nom « Script 1 », « Script 2 »… (le premier numéro libre), avec l'état des deux cases au moment du clic. Les scripts voyagent avec le fichier .var. Pour **modifier** un script enregistré : menu **Scripts du projet**, cliquez son nom (il se charge dans l'éditeur, avec ses cases), modifiez-le, puis cliquez **Mettre à jour dans le projet** : le script est remplacé sous le même nom. **Stocker comme nouveau** l'enregistre au contraire comme un nouveau script ; **✖** retire un script du projet ; on ne peut pas renommer un script. Enregistrez ensuite le projet (Ctrl+S).

**Exécution automatique.** À l'ouverture d'un projet qui contient des scripts marqués **à l’ouverture du projet** ou **à sa fermeture**, Variance demande d'abord la permission (fenêtre **Scripts du projet** : « Ce projet contient des scripts qui s’exécutent automatiquement à l’ouverture ou à la fermeture. Un script peut modifier le projet et écrire des fichiers. Autoriser ces scripts ? »).

- **Oui** : les scripts « à l'ouverture » s'exécutent tout de suite, dans l'ordre où ils ont été enregistrés, depuis le dossier du projet ; un script qui échoue n'empêche pas les suivants ; la barre d'état affiche « Scripts du projet : » suivi de la dernière ligne du journal. Les scripts « à la fermeture » s'exécuteront quand vous fermerez le projet (ou quitterez Variance).
- **Annuler** : le projet s'ouvre sans exécuter aucun script, ni à l'ouverture ni à la fermeture.

> **Attention** : un script peut modifier le projet, écrire des fichiers sur le disque, en lire, et lancer l'impression. N'acceptez jamais d'exécuter les scripts d'un projet reçu d'une source que vous ne connaissez pas. En cas de doute, répondez **Annuler**, ouvrez la fenêtre **Script** (**Outils › Scripts › Éditeur de scripts…**), puis le menu **Scripts du projet** : vous pouvez lire chaque script avant de décider.

> **Attention** : un script enregistré avec la case **à sa fermeture** dans un projet que vous n'avez pas ouvert (par exemple dans une session où vous venez de le créer) ne s'exécute pas à la fermeture de cette session : la permission est demandée à l'ouverture. Fermez et rouvrez le projet.

### Les commandes

Les arguments entre crochets sont facultatifs.

**Dossier, projet.**

| Commande | Effet |
|---|---|
| `SetPath dossier` | change le dossier de travail (chemins relatifs, `ForEach motif`) |
| `SetProjectName nom` | nom par défaut du prochain `Save` sans argument : « nom.var » dans le dossier de travail |
| `Save [fichier]` | enregistre le projet : sous `fichier` s'il est donné, sinon sous le nom de `SetProjectName`, sinon au chemin courant du projet (erreur « choose a file name » si le projet n'en a pas) |
| `Open fichier` | ouvre un projet ou importe les tables prises en charge d’un fichier .prism. Remplace le projet courant sans poser de question |
| `Close` | ferme le projet : un projet vide le remplace, sans enregistrer |

**Navigation.**

| Commande | Effet |
|---|---|
| `GoTo section [feuille]` | active une feuille : section `D`, `I`, `R`, `G` ou `L` (une lettre) ; feuille = numéro (1 par défaut) ou nom. Mémorise la section pour `ForEachSheet` |
| `GoTo +` | active la feuille suivante de la section courante (erreur s'il n'y en a pas) |

**Données.**

| Commande | Effet |
|---|---|
| `Import [fichier] [ligne] [colonne]` | importe un fichier texte ou un classeur dans la table de données active, à la ligne et à la colonne données (1 et 1 par défaut ; la colonne 0 est celle des libellés de lignes, et la colonne 1 celle des X dans une table qui en a). Sans nom de fichier, utilise le fichier de la boucle `ForEach motif`. Utilise les options d'import **par défaut** du programme (séparateur, titres et première colonne détectés, valeurs manquantes NA, N/A, ., NaN et -, astérisques = exclu), pas celles que vous avez enregistrées avec **Enregistrer ces réglages par défaut**. Les cellules visées sont écrasées |
| `InsertData [ligne] [colonne]` suivi d'un bloc `<data>` … `</data>` | insère les lignes du bloc (valeurs séparées par des tabulations ou des virgules) dans la table active |
| `ClearTable [ligne, colonne, sous-colonne]` | sans argument, efface toute la table (valeurs et libellés de lignes) ; avec des arguments, efface une seule cellule (colonne = numéro du jeu de données, sous-colonne = numéro du réplicat) |
| `SetYReplicates n` | règle le nombre de sous-colonnes (réplicats) de la table active |
| `DeleteAllDataSets` | supprime tous les jeux de données de la table active |
| `DuplicateDataTable [Clear]` | duplique la table active ; avec `Clear`, la copie est vidée de ses valeurs |
| `DuplicateFamily préfixe [Clear]` | duplique les feuilles liées à la feuille active (table, graphes, analyses…), avec le préfixe donné pour les noms ; `Clear` vide la table copiée |
| `Regenerate` | refait la simulation de la feuille de résultats active (nouveaux nombres aléatoires), comme **Relancer la simulation** |
| `RecalcAll` | recalcule toutes les analyses du projet |

`ImportLink` importe comme `Import`, puis lie la table au fichier (lien « insertion », voir « Fichiers liés et mise à jour ») : la table est réimportée chaque fois que le fichier change. `InsertDataLink` fait la même chose que `InsertData` : les données sont dans le script lui-même, il n'y a pas de fichier à lier.

**Graphes et feuilles.**

| Commande | Effet |
|---|---|
| `SetAxisLimits axe, min, max [, intervalle]` | fixe les bornes de l'axe `X`, `Y` ou `Y2` du graphe actif (et l'intervalle des graduations principales pour une échelle linéaire) |
| `SetAxisTitle [axe,] titre` | titre d'un axe du graphe actif ; sans axe, c'est l'axe Y |
| `SetGraphTitle titre` | titre du graphe actif |
| `ApplyColorScheme nom` | applique un jeu de couleurs au graphe actif (un nom inconnu arrête le script avec une erreur) |
| `CreateLayout lignes, colonnes, paysage, premier, nombre` | crée une planche à partir des graphes : grille (1 par 1 par défaut), `paysage` = 1 pour la page en paysage (0, portrait, par défaut), `premier` = numéro du premier graphe à placer (1), `nombre` = nombre de graphes (lignes × colonnes par défaut) |
| `SetSheetTitle nom` | renomme la feuille active |
| `SetInfo valeur [, clé]` | écrit une constante dans la **première** feuille de notes du projet (créée si besoin) : `clé` est le nom de la constante (créée si elle n'existe pas) ou son numéro de ligne ; sans clé, c'est la ligne 1. Attention à l'ordre : la valeur d'abord, puis la clé |

**Exports et envois.**

| Commande | Effet |
|---|---|
| `ExportPDF fichier`, `ExportSVG`, `ExportEPS`, `ExportPNG`, `ExportTIF`, `ExportJPG`, `ExportBMP` | exporte le graphe actif ou la planche active. `ExportPNG fichier [, dpi]` (idem pour `ExportTIF`, `ExportJPG`, `ExportBMP`) : résolution en dpi, 300 par défaut ; ignorée pour les formats vectoriels. Si le nom n'a pas d'extension, celle du format est ajoutée ; pour `ExportSVG`, l'extension est toujours .svg |
| `ExportEMF`, `ExportWMF` | exportent le graphe actif en EMF ou en WMF, comme la fenêtre **Exporter** |
| `ExportAllPDF fichier` | exporte **chaque graphe** (pas les planches) en PDF, dans le dossier de `fichier`, sous les noms « nom_01.pdf », « nom_02.pdf »… où *nom* est le nom de `fichier` sans extension |
| `ExportTable fichier [All]` | exporte la table de données ou les résultats actifs ; le format dépend de l'extension (csv, txt ou xml pour une table ; csv, txt ou html pour des résultats), comme pour **Fichier › Exporter › Cette feuille…** ; avec `All`, écrit **toutes les tables du projet** dans un fichier d'échange XML |
| `Print` | imprime la feuille active (imprimante par défaut, voir « Imprimer et créer un PDF ») |
| `SendToWord`, `SendToPP` | crée et ouvre un document Word ou PowerPoint avec la feuille active |

Les exports par script utilisent toujours les réglages par défaut : couleur RVB, fond non transparent, TIFF compressé en LZW. Le modèle de couleur et la transparence ne se règlent pas par script. Le format est déterminé par le nom de la commande, non par l'extension : `ExportPNG figure.jpg` écrit du PNG dans un fichier nommé .jpg.

**Tables de résultats du script.** Un script qui boucle sur des fichiers ou des simulations veut généralement noter un résultat par itération. Il remplit pour cela une **table de sortie**.

| Commande | Effet |
|---|---|
| `Table type [option]` | commence une table de sortie. `Table Text [séparateur]` (tabulation par défaut) et `Table CSV [séparateur]` (virgule) et `Table HTML` écrivent dans le fichier ouvert par `OpenOutput` ; `Table XML [fichier]` écrit un fichier XML (« output.xml » par défaut) ; tout autre mot, par exemple `Table Variance [n]`, crée dans le projet une **table de données** de type Un facteur nommée « Script output », avec un jeu de données par colonne (ou, si *n* est donné, remplace la *n*-ième table de données du projet). `Table SQL` n'est pas disponible |
| `WTable titre, valeur` | écrit `valeur` (un texte ou un nombre) dans la colonne `titre` de la ligne courante ; la colonne est créée à son premier usage |
| `WTable titre, ligne, colonne [, sous-colonne]` | écrit dans la colonne `titre` la valeur d'une cellule de la feuille **active** : pour des résultats, la ligne et la colonne du **premier onglet** (à partir de 1) ; pour une table de données, la ligne, le jeu de données et le réplicat ; pour une feuille de notes, la constante à la ligne donnée |
| `NextRow` | passe à une nouvelle ligne de la table de sortie |
| `EndTable` | termine la table de sortie et l'écrit |

Une nouvelle ligne est aussi commencée à la fin de chaque itération d'une boucle, et quand on écrit dans une colonne déjà remplie sur la ligne courante. À la fin du script, la table en cours est écrite.

**Fichier de sortie texte.**

| Commande | Effet |
|---|---|
| `OpenOutput fichier` | ouvre un fichier texte de sortie (écrit à la fermeture ou à la fin du script ; un fichier déjà ouvert est d'abord écrit) |
| `CloseOutput` | écrit et ferme le fichier de sortie |
| `WText texte [&]` | écrit un texte ; `&` en dernier argument supprime le retour à la ligne final |
| `WTitle [&]` | écrit le nom de la feuille active |
| `WDate [&]` | écrit la date du jour (AAAA-MM-JJ, en temps universel) |
| `WVersion [&]` | écrit « Variance » et le numéro de version |
| `WCell ligne, colonne [, sous-colonne] [&]` | écrit la valeur d'une cellule de la feuille active (mêmes numéros que `WTable`) |
| `WRow n`, `WCol colonne [, première ligne, dernière ligne]`, `WSheet`, `WBlock ligne, colonne [, dernière ligne, dernière colonne]` | écrit la ligne *n*, une colonne, toute la feuille ou un bloc, une ligne de sortie par ligne de la sélection (cellules séparées par des tabulations ; `WCol` écrit sa colonne sur une seule ligne). Les lignes comptent à partir de 1 ; la colonne 0 contient les libellés de lignes (ou les libellés des résultats), la colonne 1 est la première colonne de valeurs ; sans fin, la sélection va jusqu'au bout de la feuille. L'ancienne forme `WCol nom, colonne` est encore acceptée ; les variantes `WTRow`, `WTCol`, `WTSheet`, `WTBlock` écrivent la même chose **transposée** |

Les commandes `Write…` n'agissent que si un fichier est ouvert par `OpenOutput` (sinon « no output file: use OpenOutput first »). `Table Text`, `Table CSV` et `Table HTML` exigent aussi un `OpenOutput` préalable.

> **Conseil** : la table de sortie est écrite à `EndTable`, à la fin du script, ou par `CloseOutput` si elle n'est pas terminée : la table en cours va alors dans le fichier avant qu'il soit fermé.

**Divers.**

| Commande | Effet |
|---|---|
| `Exit` | arrête le script (proprement, sans erreur) |
| `Beep` | écrit « Beep » dans le journal |
| `Copy`, `Paste` | n'agissent pas : écrivent un message dans le journal (le presse-papiers n'est pas utilisé par les scripts : utilisez un export ou `SendToWord`) |
| `CloseScriptDialog`, `SetScriptDialogTitle`, `CreateLog` | acceptées pour la compatibilité, sans effet |

### Exemple 1 : importer tous les fichiers d'un dossier

Chaque fichier .csv du dossier est importé dans la première table, une ligne de résultats est ajoutée au fichier « resultats.txt » avec le nom du fichier et une valeur lue dans la feuille de résultats d'une analyse déjà configurée sur cette table.

```
// Importer chaque fichier .csv, relever un résultat
SetPath "C:\donnees\experience"
OpenOutput resultats.txt
Table Text
ForEach *.csv
  GoTo D 1
  ClearTable
  Import
  WTable "Fichier", %F
  GoTo R 1
  WTable "P", 5, 2
Next
EndTable
```

Pas à pas : `SetPath` fixe le dossier ; `OpenOutput` prépare le fichier de sortie ; `Table Text` annonce une table tabulée ; la boucle `ForEach *.csv` s'exécute une fois par fichier, `%F` valant le nom du fichier sans extension ; à chaque tour, la première table est vidée et reçoit le fichier ; `WTable "Fichier", %F` écrit le nom ; `GoTo R 1` active la première feuille de résultats (recalculée automatiquement après l'import) ; `WTable "P", 5, 2` y lit la cellule de la ligne 5, colonne 2 du premier onglet, à adapter à votre analyse ; `EndTable` écrit la table. Le fichier « resultats.txt » contient une ligne de titres (Fichier, P) puis une ligne par fichier.

### Exemple 2 : simulation de Monte-Carlo

```
// Refaire la simulation de la première feuille de résultats 100 fois
// et noter une valeur d'une autre feuille de résultats
Table Variance
ForEach 100
  GoTo R 1
  Regenerate
  GoTo R 2
  WTable "Valeur", 3, 1
Next
```

Ici `Table Variance` (tout mot qui n'est pas Text, CSV, HTML ou XML) crée une table de données dans le projet : après l'exécution, la feuille « Script output » contient les 100 valeurs, que vous pouvez décrire ou comparer comme n'importe quelle table (voir le chapitre « Simulation »).

### Exemple 3 : produire toutes les figures

```
// Un PDF et un PNG à 600 dpi pour chaque graphe
SetPath "C:\figures"
GoTo G 1
ForEachSheet
  ExportPDF %S.pdf
  ExportPNG %S.png, 600
Next
```

`GoTo G 1` règle la section sur les graphes ; `ForEachSheet` parcourt tous les graphes ; `%S` est le nom de la feuille (si le nom contient des caractères interdits dans un nom de fichier, renommez la feuille d'abord).

### Exemple 4 : un script enregistré dans le projet

Pour qu'un projet exporte automatiquement sa figure principale à la fermeture, ouvrez **Outils › Scripts › Éditeur de scripts…**, tapez :

```
GoTo L 1
ExportPDF Figure1.pdf
```

cochez **à sa fermeture**, cliquez **Stocker dans le projet**, puis enregistrez le projet. À la prochaine ouverture, acceptez les scripts ; à la fermeture, « Figure1.pdf » est écrit dans le dossier du projet.

### Conseils et pièges des scripts

- **Testez sur une copie.** Enregistrez le projet (Ctrl+S) avant de lancer un script qui modifie des tables, ou travaillez sur une copie (**Fichier › Autres enregistrements › Copie du projet…**).
- **Commencez petit.** Lancez une boucle de 3 itérations avant celle de 300, et lisez le **Journal**.
- **Les numéros de feuilles changent.** `GoTo D 1` désigne la première table dans l'ordre du navigateur ; si vous avez ajouté, supprimé ou déplacé des feuilles, le script agit sur une autre. Préférez le **nom** de la feuille quand il est stable : `GoTo R "Table 1 – Two-Group Comparisons"` (guillemets si le nom contient des espaces).
- **`Import` écrase.** Placez `ClearTable` avant `Import` quand les fichiers n'ont pas tous le même nombre de lignes, sinon les valeurs en trop du fichier précédent restent.
- **Pas de test, pas de variable.** Le langage ne sait ni faire un « si », ni calculer. Si vous avez besoin de calculs, tabulez les valeurs puis faites le calcul dans une analyse.
- **Un script automatique est un code qui s'exécute.** Ne confiez jamais l'exécution automatique de scripts d'un projet inconnu.

---

## L'outil en ligne de commande : variance-cli

`variance-cli` (`variance-cli.exe` sous Windows) exécute en **terminal**, sans fenêtre, des opérations par lots sur les projets : utile pour recalculer et exporter toutes les figures d'une série de projets, pour des tâches planifiées, ou pour automatiser une chaîne de traitement. Il utilise le même moteur que l'application : un projet exporté par `variance-cli` est identique à celui exporté depuis l'interface (avec les réglages par défaut).

Syntaxe générale : `variance-cli commande arguments`. Les noms de fichiers et de feuilles contenant des espaces se mettent entre guillemets. En cas de succès le programme rend le code 0 ; en cas d'erreur, il écrit « error: … » sur la sortie d'erreur et rend un code différent de 0.

| Commande | Effet |
|---|---|
| `info projet` | liste les feuilles du projet, par section (nom, type de table et dimensions, analyse et erreur éventuelle, type de graphe) |
| `recalc projet [--save]` | recalcule toutes les analyses ; avertit sur la sortie d'erreur pour chaque analyse en échec ; avec `--save`, enregistre le projet **sous le même nom** (il est écrasé) |
| `run script.vrs [--project projet] [--save sortie.var]` | exécute un script ; sans `--project`, part d'un projet vide ; avec `--save`, enregistre le projet résultant (le script peut aussi appeler `Save`). Affiche le journal du script, puis « N command(s) executed » |
| `export projet feuille sortie [--format fmt] [--dpi n]` | exporte un graphe ou une planche (par son nom, sans tenir compte des majuscules) ; avec `all` à la place de la feuille, exporte **tous** les graphes puis toutes les planches dans le **dossier** `sortie` (créé si besoin), sous les noms « nom_numéro.ext » |
| `table projet feuille sortie` | exporte une table de données ou des résultats ; format déterminé par l'extension (csv, txt, xml, html), comme **Fichier › Exporter › Cette feuille…** |
| `convert entrée sortie.var` | convertit un fichier d’échange .pzfx / .xml, les tables prises en charge d’un fichier .prism ou un autre projet en projet .var |
| `demo dossier [--format fmt] [--dpi n]` | crée le projet de démonstration (« demo.var ») et exporte ses graphes (PNG à 150 dpi par défaut) |
| `analyses` | liste les analyses disponibles (par famille, avec leur identifiant) |
| `equations` | liste la bibliothèque d'équations |
| `help`, `--help`, `-h` | rappel de l'utilisation ; `--version` (ou `-V`) affiche le numéro de version |

Pour `export`, le format est celui de `--format` s'il est donné, sinon celui de l'extension du fichier de sortie, sinon PDF. Les noms de format reconnus sont pdf, svg, eps, emf, wmf, png, tif (ou tiff), jpg (ou jpeg), bmp et pcx. Sans `--dpi`, la résolution est de 300. Appliqué à une table ou à des résultats, `export` produit le PDF paginé de la feuille (ou, pour un format matriciel, la première page).

Exemples :

```
variance-cli info Etude.var
variance-cli recalc Etude.var --save
variance-cli export Etude.var "Figure 1" figure1.pdf
variance-cli export Etude.var all figures --format png --dpi 600
variance-cli table Etude.var "Table 1 – Two-Group Comparisons" resultats.html
variance-cli run traitement.vrs --project Etude.var --save Etude_maj.var
variance-cli convert donnees.pzfx Etude.var
```

Pour traiter tous les projets d'un dossier, sous PowerShell :

```
Get-ChildItem *.var | ForEach-Object { variance-cli export $_.Name all "figures_$($_.BaseName)" --format pdf }
```

> **Attention** : `variance-cli` n'offre pas le choix du modèle de couleur, de la transparence ni de la compression TIFF : il exporte toujours en RVB, fond opaque, TIFF compressé en LZW. Pour ces options, utilisez la fenêtre **Exporter** de l'application.

> **Attention** : `recalc --save` écrase le projet d'origine. Travaillez sur une copie si vous voulez garder l'ancien fichier. Pour `run`, les chemins relatifs du script partent du dossier du **fichier de script**, pas du dossier courant du terminal.

---

## Erreurs fréquentes

- **Importer avec le mauvais séparateur.** Toutes les colonnes arrivent collées dans la première. Regardez l'aperçu (page **Affichage**) et choisissez **Point-virgule** ou **Tabulation**.
- **Des nombres importés comme du texte.** Un fichier français écrit « 12,5 » : avec le séparateur « virgule », la virgule décimale coupe la colonne. Choisissez **Point-virgule** si le fichier en utilise un, ou remplacez les virgules décimales dans le fichier avant l'import.
- **Les titres de colonnes pris pour des données.** Réglez **Titres de colonnes** sur **Première ligne du fichier** dans la page **Placement**.
- **Importer au mauvais endroit.** Dans une table existante, vérifiez **Insérer à la ligne** **et la colonne (0 = X ou libellés de lignes)**.
- **Un fichier lié qui écrase les valeurs saisies à la main.** Voir « Fichiers liés et mise à jour » : rompez le lien avant de modifier à la main.
- **Un lien qui ne trouve plus le fichier.** Le chemin est enregistré dans le projet : rétablissez-le ou rompez le lien.
- **Une figure floue à l'impression.** Exportez en PDF, ou en PNG/TIFF à 300 dpi au moins.
- **Un fond transparent qui devient noir.** Le logiciel de destination ne gère pas la transparence : décochez **Fond transparent**.
- **Une figure en noir et blanc illisible.** Regardez d'abord le rendu en **Niveaux de gris** : si deux séries se confondent, changez leurs couleurs ou leurs motifs dans Variance.
- **Un message sans pièce jointe.** Variance n'attache pas le fichier : glissez-le depuis l'explorateur de fichiers.
- **Un document Word introuvable.** **Exporter vers Word** crée le fichier dans le dossier temporaire : enregistrez-le ailleurs depuis Word.
- **Rien n'est imprimé.** Créez un PDF puis imprimez-le depuis votre lecteur de PDF.
- **Un script qui s'arrête avec « line N ».** Lisez le numéro de ligne et la commande ; vérifiez le nom de la section (D, I, R, G, L) et que la feuille existe.
- **Des résultats d'une boucle qui manquent.** `EndTable` avant `CloseOutput`.
- **Des fichiers EMF et WMF demandés dans un script.** Ils ne sont pas disponibles par script (un SVG est écrit à la place) : exportez-les depuis la fenêtre **Exporter**.

---

## Pour aller plus loin

- Chapitre « Premiers pas » : enregistrer le projet, les modèles, la sauvegarde automatique ; le parcours complet « deux groupes, de la table au PDF » (étapes 6 à 8).
- Chapitre « L'interface » : le menu **Fichier**, le sous-menu **Feuille › Feuilles liées**, le groupe **Sortie** du ruban, les préférences **Enregistrement et impression** et **Dossiers**.
- Chapitre « Les tables de données » : le collage direct, **Collage spécial**, l'exclusion de valeurs, les types de tables que l'import remplit.
- Chapitre « Les graphes » : régler la taille, les polices et les couleurs d'un graphe avant de l'exporter.
- Chapitre « Planches, résultats et feuilles de notes » : assembler les figures, le format de page, l'export des notes, les feuilles liées.
- Chapitre « Simulation » : ce que fait la simulation que `Regenerate` répète par script.

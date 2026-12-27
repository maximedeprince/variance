# Premiers pas

Ce chapitre vous accompagne de l'ouverture de Variance à votre première figure exportée : la fenêtre Démarrer et ses options, la création et la saisie d'une première table, le graphe créé automatiquement, une première analyse, l'enregistrement du projet, les modèles, la sauvegarde automatique et l'annulation. Il se termine par un parcours complet, sur des données d'exemple, de la table jusqu'au fichier PDF.

Rappel des conventions : l'interface de Variance s'affiche en français ou en anglais à chaud (**Affichage › Langue** / **View › Language**). Les commandes, boutons, fenêtres, onglets et options sont écrits en gras, sous le nom qu'ils portent dans l'interface en français (**Fichier › Enregistrer sous…**). Là où cette interface affiche de l’anglais (tableaux de résultats et leurs résumés, noms donnés aux nouvelles feuilles, contenu des données d’exemple, noms des palettes, noms propres), le guide garde l’anglais. Variance affiche les nombres avec un point décimal (5.251) ; dans le texte de ce guide, les nombres sont écrits à la française (5,251).

## Lancer Variance

Au lancement, Variance ouvre sa fenêtre principale avec un projet vide, sans titre (« Untitled »), et affiche par-dessus la fenêtre **Démarrer**. Un projet est un fichier unique qui contient toutes vos feuilles : tables de données, feuilles de notes, résultats d'analyses, graphes et planches. Variance travaille sur un projet à la fois.

La barre de titre de la fenêtre indique le nom du fichier du projet suivi de « - Variance », par exemple « Essai 12.var - Variance ». Un astérisque après le nom (« Untitled * ») signale des modifications non enregistrées.

Deux situations modifient ce démarrage :

- si Variance a été fermé brutalement alors qu'un projet avait des modifications non enregistrées, la fenêtre **Récupérer un travail non enregistré** remplace la fenêtre Démarrer (voir « Sauvegarde automatique et récupération ») ;
- si Variance est lancé avec un fichier (double-clic sur un fichier .var après **Outils › Associer les fichiers .var**, ou nom de fichier passé en ligne de commande), ce fichier s'ouvre directement, sans fenêtre Démarrer.

Si vous fermez la fenêtre Démarrer sans rien créer, la zone centrale affiche « Variance - Biostatistique et graphiques scientifiques » et trois boutons : **Nouvelle table…** (rouvre la fenêtre Démarrer), **Ouvrir un projet…** et **Ouvrir le projet de démonstration**.

> **Conseil** : le projet de démonstration (**Aide › Ouvrir le projet de démonstration**, ou **Projet démo** dans la fenêtre Démarrer) contient une table de chaque type, des analyses typiques (régression non linéaire, ANOVA avec comparaisons, test t apparié, ANOVA à deux facteurs, Kaplan-Meier, ACP, khi-deux, test t emboîté), des graphes annotés, une planche et une feuille de notes. Parcourez-le dans le navigateur pour voir ce que Variance sait faire.

## La fenêtre Démarrer

La fenêtre **Démarrer** crée une table de données (et son graphe) ou ouvre un fichier. Elle s'ouvre au démarrage, après **Fichier › Nouveau projet** (Ctrl+N), et chaque fois que vous demandez une nouvelle table : **Fichier › Nouvelle table…**, **Feuille › Nouvelle table…**, l'entrée **Ajouter une table…** du navigateur ou le bouton de nouvelle feuille du groupe Feuilles du ruban. **Feuille › Nouvelle table sans graphe…** ouvre la même fenêtre avec la case **Tracer aussi son graphe** décochée.

### En haut

À gauche, le titre **Nouvelle table** ; à droite, **Ouvrir…** (la fenêtre de choix de fichier, voir « Ouvrir un projet »), **Récents** (menu déroulant listant les fichiers récents et les modèles de l'utilisateur), **Projet démo** (remplace le projet en cours par le projet de démonstration, après confirmation s'il y a des modifications non enregistrées), **Quel test choisir ?** (quelques questions mènent à l'analyse et au type de table, voir le chapitre « Choisir une analyse »), **Guide** (ce guide, à sa page d'accueil), **Tutoriel** (le premier chapitre du tutoriel de statistiques) et une petite icône d'options (**Thème et langue**) pour régler le mode clair, sombre ou système et la langue de l'interface dès le démarrage.

### Les cartes des types de tables

Huit cartes, sur deux rangées, présentent les types de tables selon leur usage : **Un facteur** (comparer des groupes), **Deux facteurs** (groupes selon deux facteurs), **Imbriqué** (unités mesurées plusieurs fois), **XY** (courbes et régression), **Survie** (délai avant un événement), **Contingence** (effectifs par catégorie), **Proportions** (parts d'un total) et **Variables multiples** (plusieurs variables par sujet). Un clic sélectionne une carte ; la phrase dessous décrit le type choisi, et la fenêtre montre ses réglages à gauche et un aperçu à droite.

### Réglages et aperçu

La colonne **Paramètres** dépend du type de table ; elle est décrite dans le tableau suivant. Pour tous les types sauf **Proportions** (qui n'a qu'une série), le champ **Séries** fixe le nombre de séries, de 1 à 200 ; pour **Variables multiples**, il s'appelle **Variables**.

| Type | Réglages | Séries par défaut |
|---|---|---|
| XY | **Valeurs X** : **Nombres**, **Nombres ± erreur (barres horizontales)**, **Dates**, **Temps écoulés** ; **Valeurs Y** (voir plus bas) | 3 |
| Un facteur | **Valeurs** : **Groupes indépendants, valeurs en colonnes**, **Valeurs appariées, un sujet par ligne**, ou **Centre et erreur calculés ailleurs** | 3 |
| Deux facteurs | **Valeurs Y** (voir plus bas) | 3 |
| Contingence | « Rien à régler : la table démarre vide. » | 2 |
| Survie | **Temps** : **Temps écoulés** ou **Dates de début et de fin** ; **Unité** : jours, semaines, mois ou ans | 2 |
| Proportions | « Rien à régler : la table démarre vide. » | 1 (fixe) |
| Variables multiples | « Rien à régler : la table démarre vide. » | 5 |
| Imbriqué | **Unités / groupe** (1 à 100, 3 par défaut) | 2 |

La liste **Valeurs Y** des tables XY et Deux facteurs propose trois entrées :

- **Une valeur par point** : une sous-colonne par série ;
- **Réplicats côte à côte** : n sous-colonnes de réplicats, fixées par **Réplicats** (2 à 100, 2 par défaut) ;
- **Centre et erreur calculés ailleurs** : vous saisissez des résumés calculés ailleurs ; la liste **Saisi comme** propose **Moyenne, ET, N** (par défaut), **Moyenne, ESM, N**, **Moyenne, %CV, N**, **Moyenne, ET**, **Moyenne, ESM**, **Moyenne, %CV**, **Moyenne, +erreur, −erreur** et **Moyenne, limite haute, limite basse**.

Pour une table **Un facteur**, la première entrée crée une seule sous-colonne par groupe (chaque valeur d'un groupe sur sa propre ligne) ; la deuxième prépare des données appariées : le graphe créé est un graphe **Avant-après** et les dix premières lignes sont étiquetées « Subject 1 » à « Subject 10 ». Pour une table **Survie**, l'unité choisie donne le titre de la colonne X (« Days elapsed », « Weeks elapsed »…) ; chaque ligne est un sujet, avec son temps en X et 1 (événement) ou 0 (censuré) dans la colonne de son groupe. Pour une table **Imbriqué**, chaque sous-colonne est une unité expérimentale (un animal, une culture) et chaque ligne de cette sous-colonne l'une de ses mesures répétées.

La colonne **Aperçu** montre la table telle qu'elle sera créée (colonne X, séries, sous-colonnes, avec des noms d'exemple) et une vignette du graphe qui l'accompagne. Les deux suivent vos réglages.

> **Conseil** : ces choix ne sont pas définitifs. Le type de table, les formats de X et de Y, le nombre de réplicats et de séries se changent ensuite dans **Format › Type et format de table…** (voir le chapitre « Tables de données »).

### Commencer par un exemple

Sous les réglages, **Démarrer avec** propose **Table vide** (construite selon les réglages) ou **Exemple** : une table déjà remplie avec l'un des jeux d'exemple du type choisi, à choisir dans la liste qui apparaît. Les réglages sont alors grisés : la structure est celle de l'exemple.

Les jeux d'exemple sont fixes : ils donnent toujours les mêmes valeurs (à quatre chiffres significatifs), ce qui permet de refaire les exemples de ce guide et du tutoriel de statistiques et de comparer vos résultats.

| Type | Exemples proposés |
|---|---|
| XY | **Dose-réponse (log de la dose, réplicats)** : 11 doses (log[Agonist], M, de −9 à −4), séries « Control » et « With antagonist », triplicats ; **Régression linéaire simple** : « Sample A » et « Sample B » en fonction du temps (min) ; **Décroissance exponentielle (cinétique)** : « Concentration » en fonction du temps (h), dupliquats ; **Vitesse enzymatique vs substrat** : « Velocity » en fonction de [Substrate], µM, dupliquats |
| Un facteur | **Trois groupes (ANOVA à un facteur)** : « Control », « Treated A », « Treated B », 8 valeurs chacun ; **Données appariées (avant/après)** : « Before » et « After », 10 sujets ; **Deux groupes (test t)** : « Wild type » (12 valeurs) et « Knock-out » (10 valeurs) |
| Deux facteurs | **ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats)** : lignes « Placebo », « Low dose », « High dose », séries « Male » et « Female » |
| Contingence | **Traitement et issue (2×2)** : « Treated » et « Placebo » × « Disease » et « No disease » |
| Survie | **Survie de deux groupes** : « Standard » et « New treatment », 12 sujets par groupe, temps en jours |
| Proportions | **Répartition de catégories** : quatre catégories de pois (« Round yellow » 315, « Round green » 108, « Wrinkled yellow » 101, « Wrinkled green » 32) |
| Variables multiples | **Étude clinique (variables continues, catégorielles et issue)** : 40 individus, variables « Age », « Weight », « Height », « Sex », « Response », « Time », « Event » |
| Imbriqué | **Plan emboîté (2 traitements × 3 animaux × 4 mesures)** : « Control » et « Treated », 3 sous-colonnes (animaux), 4 mesures chacune |

### Fichiers récents, exemples et modèles

En haut, à côté de **Ouvrir…**, le menu **Récents** liste les dix derniers fichiers ouverts ou enregistrés, suivis d'au plus douze exemples et modèles du dossier des exemples, par ordre alphabétique. Un clic ouvre le fichier ; l'info-bulle montre son chemin complet. Le dossier des exemples est celui réglé dans **Préférences › Dossiers › Modèles et exemples** ; s'il est vide, le sous-dossier Examples du dossier de configuration de Variance (%APPDATA%\Variance\Examples sous Windows).

### Créer : le bouton Créer

En bas à droite se trouvent la case **Tracer aussi son graphe** (cochée par défaut) et le bouton **Créer**. Un clic sur **Créer** :

1. crée la table dans la section **Tables** du navigateur, nommée « Table 1 », « Table 2 »… (le numéro suit le nombre de tables ; deux feuilles d'une même section ne portent jamais le même nom) ;
2. lui donne au moins 30 lignes (d'autres lignes apparaissent dès que vous saisissez plus bas) ;
3. si la case est cochée, crée un graphe du même nom dans la section **Graphes**, du type par défaut pour la table (voir « Le graphe automatique ») ;
4. si **Préférences › Feuille de notes › Créer une feuille de notes avec chaque nouvelle table** est cochée, crée aussi des notes « Notes – Table 1 » rattachées à la table ;
5. affiche la table, prête pour la saisie, et ferme la fenêtre Démarrer.

Pour des X saisis en dates, le titre de la colonne X devient « Days (from the first date) » ; pour des durées, « Hours ».

> **Attention** : **Fichier › Nouveau projet** (Ctrl+N) remplace le projet ouvert par un projet vide. S'il a des modifications non enregistrées, Variance demande d'abord « Abandonner les modifications non enregistrées du projet actuel ? » avec trois boutons : **Enregistrer** (enregistrer, puis continuer), **Ne pas enregistrer** (abandonner les modifications) et **Annuler**. Pour ajouter une table au projet ouvert, utilisez plutôt **Fichier › Nouvelle table…**.

## Créer et remplir une première table

But : saisir vos propres valeurs dans une table vide. L'exemple ci-dessous crée une table **Un facteur** à trois groupes ; la saisie se fait de la même manière dans tous les types de tables.

1. Ouvrez la fenêtre Démarrer (au démarrage, ou **Fichier › Nouvelle table…**).
2. Cliquez la carte **Un facteur**.
3. Laissez **Table vide** et, sous **Valeurs**, **Groupes indépendants, valeurs en colonnes**. Réglez **Séries** sur 3.
4. Laissez **Tracer aussi son graphe** cochée et cliquez **Créer**.
5. La table « Table 1 » s'affiche. Au-dessus de la grille, une ligne rappelle le type (« Table Un facteur (1 réplicat) ») et offre trois boutons : **Formater la table…**, **Analyser…** et **Graphe**.
6. Donnez un titre à chaque groupe : double-cliquez le haut de l'en-tête de la colonne A, où s'affichent la lettre « A » et le titre par défaut « Series A », tapez le titre, puis Entrée. Faites de même pour B et C.
7. Cliquez la première cellule de la colonne A et tapez la première valeur : la saisie remplace le contenu de la cellule. Entrée valide et descend d'une ligne ; Tab valide et passe à la colonne de droite ; Maj+Entrée et Maj+Tab vont dans l'autre sens ; les flèches valident aussi une valeur que vous venez de taper.
8. Continuez groupe par groupe. Les groupes peuvent avoir des effectifs différents : laissez simplement vides les cellules du bas des colonnes plus courtes.

Ce qu'il faut savoir dès la première saisie :

- le point et la virgule sont acceptés comme séparateur décimal (« 2,5 » et « 2.5 » donnent la même valeur) ; le signe moins typographique (−) est reconnu ;
- un texte tapé dans une colonne de nombres est conservé mais affiché en rouge, et la barre d'état indique « « … » n’est pas un nombre : il est gardé comme texte et ignoré par les analyses » : analyses et graphes l'ignorent ;
- une valeur suivie d'un astérisque (`12*`) est saisie comme valeur exclue : elle reste visible (en bleu, avec son astérisque) mais n'entre ni dans les analyses ni dans les graphes ; Ctrl+Maj+D exclut ou réintègre les valeurs sélectionnées ;
- F2 ou un double-clic modifient le contenu d'une cellule sans l'effacer ; Échap annule la modification en cours ;
- Suppr ou Retour arrière effacent les cellules sélectionnées ;
- la colonne la plus à gauche, « Étiquette », reçoit les étiquettes de lignes (noms des sujets, des catégories…) ; elle reste étroite tant qu'elle est vide ;
- Ctrl+V colle un bloc copié dans un tableur à partir de la cellule active ; si le bloc déborde à droite, Variance ajoute les jeux de données nécessaires.

Tout le détail (sélection, copier-coller, Collage spécial, séries, insertion de lignes et de colonnes, formats de saisie, changement de type) est au chapitre « Les tables de données ». Pour lire un fichier texte ou un classeur au lieu de saisir, utilisez **Fichier › Importer des données…** (chapitre « Importer, exporter, imprimer »).

> **Conseil** : la barre d'état, en bas de la fenêtre, indique la position du curseur et le nombre de lignes utilisées, par exemple « Ligne 3 · A · 8 lignes utilisées ».

## Le graphe automatique

Si la case **Tracer aussi son graphe** était cochée, un graphe portant le nom de la table apparaît dans la section **Graphes** du navigateur. Cliquez-le pour l'afficher. Il est lié à la table : toute valeur saisie, modifiée, exclue ou effacée le met à jour aussitôt.

Le type de graphe créé dépend du type de table :

| Type de table | Graphe créé |
|---|---|
| XY | **Points reliés par une ligne** |
| Un facteur | **Nuage de points** (chaque valeur, avec la moyenne et l'écart type) ; **Avant-après** pour des données appariées |
| Imbriqué | **SuperPlot** (réplicats techniques colorés par réplicat biologique, moyennes des réplicats et moyenne globale ± erreur) |
| Deux facteurs et Contingence | **Barres groupées** |
| Survie | **Courbe de survie (escalier)** |
| Proportions | **Diagramme circulaire** |
| Variables multiples | **Graphe à bulles** |

Un type choisi avec la case **Définir par défaut pour les tables …** des fenêtres **Nouveau graphe** et **Type de graphe** devient le type créé par défaut pour ce type de table.

Pour modifier le graphe : **Format › Type de graphe…** change son type (vignettes par famille et aperçu) ; un double-clic sur un élément (axe, jeu de données, légende) ouvre la fenêtre de mise en forme correspondante ; le bouton **Formater le graphe…** au-dessus du graphe ouvre la mise en forme complète ; le titre et les titres des axes se modifient sur place par double-clic. Tout cela est décrit au chapitre « Les graphes ».

Pour faire un autre graphe des mêmes données : **Feuille › Nouveau graphe…**, le bouton **Graphe** au-dessus de la table, ou **Ajouter un graphe…** dans la section **Graphes** du navigateur. Si vous aviez décoché la case, c'est aussi le moyen de créer le premier graphe.

## Une première analyse avec la fenêtre Choisir une analyse

But : analyser les données d'une table, par exemple comparer deux groupes. Le point d'entrée général est la fenêtre **Choisir une analyse**, qui présente toutes les analyses et n'active que celles qui conviennent au type de la table.

### Ouvrir la fenêtre Choisir une analyse

Affichez la table (ou un graphe de cette table, ou une feuille de résultats dont vous voulez analyser une table de sortie), puis utilisez au choix :

- le bouton **Analyser** du groupe Analyses du ruban ;
- le bouton **Analyser…** au-dessus de la table ;
- **Analyse › Choisir une analyse…** ;
- **Feuille › Nouvelle analyse…**, ou l'entrée **Ajouter une analyse…** de la section **Résultats** du navigateur ;
- **Nouvelle analyse…** dans le menu contextuel d'une table du navigateur.

### Les deux moitiés de la fenêtre

À gauche, **Analyse** : un champ **Rechercher…** filtre les analyses par leur nom ou par des mots courants (« comparer 3 groupes », « avant après », « khi deux ») ; dessous, les analyses sont rangées par famille (**Préparer les données**, **Décrire et explorer**, **Courbes et régression**, **Comparer des groupes**, **Accord et diagnostic**, **Survie**, **Classification**, **Simuler**), précédées de **Utilisées récemment** (les huit dernières analyses lancées, mémorisées d'une session à l'autre). Une analyse grisée ne s'applique pas à ce type de table ; l'info-bulle de chaque analyse la décrit. Variance présélectionne la dernière analyse utilisée qui convient à la table.

À droite, **Jeux de données à analyser** : la liste **Table** choisit les données (toute table du projet, ou une table de sortie d'une analyse, notée « nom des résultats › nom de la table de sortie ») ; dessous, une case par jeu de données (« A: Wild type »…) ; **Tout sélectionner** et **Tout désélectionner** cochent ou décochent tout.

Cliquez **OK** (ou double-cliquez l'analyse) : la fenêtre des paramètres de l'analyse s'ouvre.

> **Conseil** : si vous ne savez pas quelle analyse prendre, cliquez **Quel test choisir ?**, en bas à gauche (aussi **Analyse › Quel test choisir ?**, même sans table). Quelques questions mènent à l'analyse, ouvrent ses réglages déjà remplis, ou indiquent la table à créer ; voir le chapitre « Choisir une analyse ».

### La fenêtre des paramètres

Son titre est le nom de l'analyse suivi de « - Paramètres ». Une phrase rappelle ce que fait l'analyse ; des onglets regroupent les options (leur nom dépend de l'analyse : **Plan expérimental**, **Options**…) ; l'onglet **Jeux de données** permet encore de cocher ou décocher des jeux de données. L'onglet **Options** contient toujours **Chiffres significatifs** et **Format des valeurs p**, dont les valeurs initiales viennent de **Préférences › Analyse** (4 chiffres significatifs et le style standard des P, par défaut).

En bas :

- **OK** lance l'analyse ;
- **Annuler** ferme sans rien créer ;
- **Par défaut** remet les paramètres par défaut de l'analyse ;
- **Enregistrer par défaut** : les choix faits (sauf les jeux de données) deviennent les valeurs initiales de cette analyse les fois suivantes.

Les options de chaque analyse sont expliquées en détail dans le tutoriel de statistiques.

### La feuille de résultats

L'analyse crée une feuille dans la section **Résultats**, nommée d'après l'analyse et la table (par exemple « Table 1 – Two-Group Comparisons »), et l'affiche. En haut, le nom complet de l'analyse et les boutons **Paramètres…** (Ctrl+Maj+A), **Copier** et **Exporter…** ; dessous, « Table d’entrée : » suivi du nom de la table. Les résultats sont répartis en onglets (**Résultats**, **Résidus**, **Statistiques descriptives**…) ; les onglets marqués ⊞ sont des tables de sortie, que l'on peut représenter par un graphe (**Tracer ces résultats**) ou analyser à leur tour (**Analyser ces résultats**). Ctrl+1, Ctrl+2 et Ctrl+3 affichent les trois premiers onglets ; Ctrl+Tab et Ctrl+Maj+Tab passent d'un onglet au suivant ou au précédent.

Les résultats sont liés aux données : modifiez une valeur de la table et l'analyse est recalculée aussitôt, comme ses graphes. Pour figer des résultats, utilisez **Feuille › Verrouiller la feuille** ou la case **Verrouiller les résultats (sans recalcul)** de l'Inspecteur. Pour changer les options après coup : Ctrl+Maj+A ou **Format › Paramètres d’analyse…** ; pour changer les données analysées : **Format › Données analysées…** (voir le chapitre « Planches, résultats et feuilles de notes »).

Certaines analyses complètent les graphes : les régressions (non linéaire, linéaire simple, logistique simple, Deming, spline/LOWESS, interpolation d'une courbe d'étalonnage) ajoutent leur courbe au graphe des données, ou en créent un s'il n'existe pas ; d'autres créent un graphe de leur table de sortie (par exemple Transformation, Tests t ligne par ligne, Concordance de Bland-Altman, Courbe ROC). Une analyse et le graphe qu'elle crée s'annulent en une seule fois.

> **Conseil** : les six petits boutons de la première ligne du groupe Analyses du ruban lancent directement une analyse sur la table affichée, sans passer par **Choisir une analyse** : régression non linéaire, régression linéaire simple, test t, ANOVA à un facteur, courbes de survie (Kaplan-Meier) et statistiques descriptives. Un bouton est grisé quand l'analyse ne s'applique pas au type de la table.

## Enregistrer le projet

Un projet Variance s'enregistre dans un seul fichier d'extension **.var**, qui contient toutes ses feuilles : données, analyses avec leurs paramètres, graphes, planches, feuilles de notes, notes autocollantes, fichiers joints et scripts. Les résultats des analyses sont recalculés à l'ouverture.

### Enregistrer et Enregistrer sous

1. **Fichier › Enregistrer** (Ctrl+S), ou le bouton d'enregistrement du groupe Projet du ruban. Pour un projet jamais enregistré, Variance ouvre la fenêtre d'enregistrement, comme **Enregistrer sous…**.
2. **Fichier › Enregistrer sous…** (Ctrl+Maj+S) enregistre sous un autre nom ; le nom proposé est « Project.var ». Un nom donné sans extension reçoit .var.
3. Après l'enregistrement, l'astérisque disparaît de la barre de titre et la barre d'état affiche « Enregistré » (ou « Enregistré » suivi du chemin pour **Enregistrer sous…**).

Le dossier proposé par la fenêtre de fichiers est celui de **Préférences › Dossiers › Projets** s'il est renseigné et existe ; sinon, celui que choisit le système (en général le dernier utilisé).

L'enregistrement est sûr : Variance écrit d'abord un fichier temporaire, vérifie qu'il se relit, puis seulement remplace l'ancien fichier. Une panne pendant l'enregistrement laisse donc l'ancienne version intacte.

> **Conseil** : le fichier .var est une archive zip contenant manifest.json (application et version du format) et project.json (le projet). Il peut être conservé et archivé tel quel ; une version de Variance refuse avec un message clair un fichier écrit dans un format plus récent qu'elle.

### Autres façons d'enregistrer

Le sous-menu **Fichier › Autres enregistrements** regroupe les enregistrements particuliers :

- **Copie du projet…** : écrit une copie du projet (nom proposé « Copy.var ») ; le projet ouvert garde son nom et son fichier ;
- **Comme modèle…** : enregistre un modèle (.vart, voir plus bas) ;
- **Comme exemple…** : enregistre un modèle dans le dossier des exemples ; il apparaît ensuite dans la fenêtre Démarrer sous **Récents** ;
- **Feuilles liées en projet…** : écrit les feuilles liées à la feuille active dans un nouveau projet .var, données comprises ;
- **Feuilles liées en méthode…** : les enregistre comme modèle (leur table, analyses, graphes, planches et notes rattachées), données vidées ;
- **Renommer le fichier…** : enregistre le projet sous un nouveau nom et supprime l'ancien fichier (pour un projet jamais enregistré, comme **Enregistrer sous…**).

Le bouton d'enregistrement sous du ruban (à droite du bouton d'enregistrement) ouvre un menu avec **Enregistrer sous…**, **Enregistrer une copie…** et **Enregistrer comme modèle…**.

## Ouvrir un projet

> **Vous venez de GraphPad Prism ?** Retrouvez vos commandes habituelles et vérifiez ce que l’import d’un fichier .prism ou .pzfx conserve.

[Consulter le guide de transition complet](07-prism-transition.md)

1. **Fichier › Ouvrir…** (Ctrl+O), le bouton d'ouverture du ruban (son menu propose aussi **Ouvrir…** et les huit derniers fichiers), **Ouvrir…** dans la fenêtre Démarrer, ou simplement par **glisser-déposer** d'un fichier sur la fenêtre Variance.
2. Choisissez le fichier. La fenêtre s'ouvre sur « Tous les projets pris en charge (.var, .prism, .pzfx, .xml) » (qui inclut aussi `.prismt` et `.vart`) et propose des filtres par format ainsi que « Tous les fichiers ».
3. Si le projet ouvert a des modifications non enregistrées, Variance demande « Abandonner les modifications non enregistrées du projet actuel ? » : **Enregistrer**, **Ne pas enregistrer** ou **Annuler**.
4. Le projet s'ouvre à la place du projet courant ; toutes ses analyses sont recalculées et sa première table de données s'affiche. La barre d'état indique « Opened » suivi du chemin.

Selon le fichier :

- un **.var** s'ouvre avec son nom : **Enregistrer** l'enregistre au même endroit ;
- un modèle **.vart** crée un nouveau projet sans titre, avec la structure du modèle et des tables vides ; le modèle lui-même n'est pas modifié ;
- un fichier d'échange **.pzfx** ou **.xml** est lu (tables, titres de sous-colonnes, dates/durées, niveaux catégoriels, feuilles d'informations, constantes et notes) et donne un projet sans titre, à enregistrer en .var. Pour un fichier Prism `.pzfx`/`.xml`, Variance affiche un bilan d’import avec lien vers le guide de transition et bouton optionnel **Créer des graphes…** ;
- un fichier **.prism** ou **.prismt** ouvre les tables de données prises en charge, les feuilles d’informations (notes et constantes) et, au mieux, les feuilles de graphes liées (type, titres, orientation, légende, titres/échelles/bornes d'axes) dans un projet sans titre. Variance affiche un bilan d’import signalant les éventuelles tables ou graphes ignorés, avec bouton optionnel **Créer des graphes…**. Les analyses, résultats et planches restent dans le fichier source. Enregistrez le projet importé en .var.

Si le projet contient des scripts qui s'exécutent automatiquement à l'ouverture ou à la fermeture, Variance demande d'abord votre accord (fenêtre **Scripts du projet** : « Ce projet contient des scripts qui s’exécutent automatiquement à l’ouverture ou à la fermeture. Un script peut modifier le projet et écrire des fichiers. Autoriser ces scripts ? »). **Oui** les exécute, **Annuler** ouvre le projet sans les exécuter.

Pour n'ajouter que certaines feuilles d’un autre fichier au projet ouvert, utilisez **Fichier › Ajouter des feuilles d’un fichier…** ou **Fichier › Importer des données…**. Les deux acceptent les fichiers `.var`, `.vart`, `.pzfx`, `.xml`, `.prism` et `.prismt` et ouvrent le sélecteur **Importer des feuilles** dès que le fichier contient plusieurs feuilles. Les noms et les liens entre les feuilles prises en charge sont conservés, avec un ajustement des noms si nécessaire.

> **Conseil** : **Outils › Associer les fichiers .var** associe les fichiers .var et .vart à Variance ; un double-clic sur un projet dans l'explorateur de fichiers l'ouvre alors directement.

### Fichiers récents

Variance retient les dix derniers fichiers ouverts ou enregistrés (dans ses préférences) :

- **Fichier › Fichiers récents** les liste tous (« (aucun) » si la liste est vide) ;
- le menu du bouton d'ouverture du ruban montre les huit premiers ;
- la fenêtre Démarrer montre les six premiers.

### Fermer et quitter

- **Fichier › Fermer** (Ctrl+W ou Ctrl+F4) ferme le projet et laisse la fenêtre vide ; **Fichier › Tout fermer** fait de même (un seul projet est ouvert à la fois).
- **Fichier › Quitter** (Ctrl+Q) ou la case de fermeture de la fenêtre quittent l'application. S'il y a des modifications non enregistrées, Variance demande « Le projet contient des modifications non enregistrées. Quitter quand même ? » avec **Enregistrer**, **Ne pas enregistrer** et **Annuler**.

## Les modèles

Un modèle (.vart) est un projet dont les tables ont été vidées : il garde les types et la structure des tables, leurs titres, les analyses avec leurs paramètres, les graphes avec leur mise en forme, les planches et les feuilles de notes, mais aucune valeur ni aucun résultat. Il sert à refaire la même expérience sur de nouvelles données.

1. Préparez un projet complet (tables, analyses, graphes, planche).
2. **Fichier › Autres enregistrements › Comme modèle…** (ou **Enregistrer comme modèle…** dans le menu du bouton d'enregistrement sous du ruban) ; le nom proposé est « Template.vart ».
3. Pour réutiliser le modèle : ouvrez-le (**Fichier › Ouvrir…**, filtre « Modèle »), saisissez ou collez les nouvelles données : analyses et graphes se remplissent. Enregistrez le résultat sous un nouveau nom (.var).

Pour qu'un modèle apparaisse dans la fenêtre Démarrer, enregistrez-le dans le dossier des exemples : c'est ce que fait **Fichier › Autres enregistrements › Comme exemple…**, qui ouvre directement ce dossier (**Préférences › Dossiers › Modèles et exemples**, ou par défaut le sous-dossier Examples du dossier de configuration). La fenêtre Démarrer liste aussi les projets .var placés dans ce dossier (avec leurs données).

> **Conseil** : pour refaire un seul ensemble de feuilles liées sur de nouvelles données dans le même projet, utilisez plutôt **Feuille › Feuilles liées › Copier les feuilles liées avec une table vide…** : les feuilles liées à la feuille active sont dupliquées avec des tables vides (feuilles nommées « New … »), prêtes à recevoir les nouvelles valeurs. Si les nouvelles données sont déjà dans une table, **Feuille › Feuilles liées › Réutiliser les analyses et graphes d’une autre table…** y reproduit les analyses et les graphes de l'expérience déjà traitée.

## Sauvegarde automatique et récupération

Variance enregistre régulièrement une copie de secours du projet pour que vous ne perdiez pas votre travail en cas de panne. Les réglages sont dans **Outils › Préférences…**, rubrique **Enregistrement et impression** :

- **Sauvegarde automatique toutes les (minutes, 0 = jamais)** : intervalle des copies, de 0 (jamais) à 120 minutes ; 5 par défaut ;
- **Sauvegarder aussi en changeant de feuille** : une copie aussi à chaque changement de feuille (décochée par défaut) ;
- **Proposer la récupération au démarrage** : propose de récupérer les copies au démarrage (cochée par défaut).

Fonctionnement :

- une copie n'est écrite que si le projet a des modifications non enregistrées ; la barre d'état affiche alors « Backup saved: » suivi du chemin ;
- la copie s'appelle « nom du projet.autosave.var » (« Untitled.autosave.var » pour un projet jamais enregistré) et se trouve dans le sous-dossier autosave du dossier de configuration de Variance (%APPDATA%\Variance\autosave sous Windows) ;
- elle est supprimée quand vous enregistrez le projet avec **Enregistrer** et quand vous le fermez normalement (fermeture, nouveau projet, ouverture d'un autre projet, sortie de Variance) ;
- votre fichier .var n'est jamais modifié par la sauvegarde automatique.

Si Variance s'est arrêté brutalement, les copies restent sur le disque. Au démarrage suivant, la fenêtre **Récupérer un travail non enregistré** s'ouvre : « Variance s’est fermé alors que ces projets avaient des modifications non enregistrées. Des sauvegardes automatiques ont été conservées : », puis une ligne par copie avec son âge (« il y a 12 min », « il y a 3 h », « il y a 2 jours ») et deux boutons :

- **Récupérer** ouvre la copie comme un nouveau projet sans titre et modifié ; la barre d'état rappelle « Récupéré : choisissez Fichier › Enregistrer sous pour garder ce projet » ;
- **Supprimer** supprime la copie du disque.

**Fermer** ferme la fenêtre sans rien faire ; les copies restantes seront proposées au prochain démarrage.

> **Attention** : la sauvegarde automatique est un filet de sécurité, pas un enregistrement. Une copie récupérée n'est pas votre fichier : enregistrez-la aussitôt avec **Fichier › Enregistrer sous…**, en comparant au besoin avec la dernière version enregistrée.

## Annuler et rétablir

Presque toutes les opérations qui modifient le projet s'annulent : saisie et effacement de valeurs, collage, exclusion, changement de format ou de type de table, création ou suppression de feuilles, analyses et leurs paramètres, mise en forme des graphes et des planches, objets dessinés, étiquettes de couleur, verrouillage des feuilles, notes autocollantes, scripts enregistrés dans le projet.

- **Édition › Annuler** (Ctrl+Z, ou Alt+Retour arrière) annule la dernière opération ; le menu en donne le nom, par exemple « Annuler Modifier la cellule » ou « Annuler Nouvelle analyse ».
- **Édition › Rétablir** (Ctrl+Y, ou Ctrl+Maj+Z) rétablit l'opération annulée.
- Les boutons du groupe Édition du ruban font de même ; leur info-bulle nomme l'opération.

Règles utiles :

- l'historique garde les 100 dernières opérations ; il est vidé quand vous ouvrez un projet, en créez un nouveau ou fermez le projet ;
- une analyse et le graphe qu'elle crée s'annulent en une seule fois ; les modifications répétées d'un même réglage sur les mêmes feuilles, à moins d'une seconde et demie d'intervalle (frappe dans une note autocollante, glissement d'un curseur), forment une seule étape ;
- annuler la suppression d'une feuille la restaure et l'affiche ; après une annulation, les analyses concernées sont recalculées ;
- pendant la frappe dans une cellule ou dans un champ de texte, Ctrl+Z agit sur ce texte ; validez (Entrée) ou quittez le champ (Échap) pour annuler des opérations du projet ;
- ne s'annulent pas : les préférences, l'affichage (zoom, panneaux, thème, largeur des colonnes) et les opérations sur les fichiers (enregistrement, export, impression).

## Premier parcours complet : deux groupes, de la table au PDF

Ce parcours enchaîne toutes les étapes d'un travail réel sur les données d'exemple **Deux groupes (test t)** : un niveau d'expression mesuré chez 12 souris sauvages (« Wild type ») et 10 souris knock-out (« Knock-out »). Question posée : le niveau moyen diffère-t-il entre les deux génotypes ? Comptez une dizaine de minutes. Les valeurs étant fixes, vous devez obtenir exactement les résultats indiqués.

### Étape 1 : Créer la table

1. Ouvrez la fenêtre Démarrer (au démarrage, ou Ctrl+N).
2. Cliquez **Un facteur**.
3. Choisissez **Exemple**, puis **Deux groupes (test t)**.
4. Laissez **Tracer aussi son graphe** cochée et cliquez **Créer**.

La table « Table 1 » contient deux jeux de données :

| Jeu | Valeurs |
|---|---|
| A : Wild type (n = 12) | 5.584, 5.303, 5.128, 4.836, 5.718, 5.605, 5.206, 5.238, 5.235, 4.432, 5.348, 5.378 |
| B : Knock-out (n = 10) | 6.222, 7.028, 6.113, 6.26, 5.928, 7.277, 6.778, 7.058, 7.034, 5.578 |

### Étape 2 : Regarder les données

1. Cliquez **Graphes › Table 1** dans le navigateur.
2. Le graphe **Nuage de points** montre chaque souris par un point, avec la moyenne et l'écart type (SD) de chaque groupe. Regardez-le avant toute analyse : valeurs aberrantes, asymétrie, dispersions très différentes ?
3. Double-cliquez le titre de l'axe Y (« Value ») et remplacez-le, par exemple par « Expression (u.a.) » ; Entrée valide.

Ici, les deux nuages se recouvrent peu ; la dispersion paraît un peu plus grande chez les knock-out.

### Étape 3 : Lancer le test t

1. Cliquez le bouton **Analyser** du ruban (groupe Analyses). La fenêtre **Choisir une analyse** s'ouvre sur la table « Table 1 » (depuis un graphe, c'est sa table qui est proposée), avec les deux jeux de données cochés.
2. Dans **Comparer des groupes**, cliquez **Comparaisons de deux groupes**, puis **OK**.
3. Dans la fenêtre **Comparaisons de deux groupes - Paramètres**, onglet **Plan expérimental**, vérifiez : **Non apparié** (les souris des deux groupes sont différentes) ; **Gaussienne : test paramétrique** ; **Test t non apparié (ET égaux)** ; **Première colonne (A)** = Wild type ; **Deuxième colonne (B)** = Knock-out.
4. Onglet **Options** : **Bilatéral**, **Niveau de confiance (%)** = 95, **Seuil de signification (alpha)** = 0.05. Cliquez **OK**.

La feuille « Table 1 – Two-Group Comparisons » s'affiche dans la section **Résultats**.

### Étape 4 : Lire les résultats

L'onglet **Résultats** donne :

| Ligne affichée | Valeur | Ce qu'elle signifie |
|---|---|---|
| P value | <0.0001 | probabilité d'observer une différence au moins aussi grande si les moyennes des deux populations étaient égales |
| Significance code | `****` | `*` P < 0,05 ; `**` P < 0,01 ; `***` P < 0,001 ; `****` P < 0,0001 ; ns sinon |
| Difference significant at α = 0.05 | Yes | P est inférieur au seuil alpha choisi |
| t | 6.391 | statistique t |
| df | 20 | degrés de liberté (12 + 10 − 2) |
| Mean of column A (Wild type) | 5.251 | moyenne du groupe A |
| Mean of column B (Knock-out) | 6.528 | moyenne du groupe B |
| Difference between means (B - A) | 1.277 | différence B − A |
| SEM of the difference | 0.1998 | erreur standard de la différence |
| 95% CI | 0.86 to 1.693 | intervalle de confiance à 95 % de la différence |
| R squared (eta squared) | 0.6713 | part de la variance totale expliquée par le groupe |
| F | 2.74 | rapport des variances (la plus grande sur la plus petite) |
| DFn | 9 | degrés de liberté de la plus grande variance |
| DFd | 11 | degrés de liberté de la plus petite variance |
| P value (du test F) | 0.1183 | test de l'égalité des variances |
| Sample size, column A / column B | 12 / 10 | effectifs analysés |

Vous pouvez retrouver le t à la main à partir de l'onglet **Statistiques descriptives** (écarts types 0,3494 et 0,5784) :

```
variance commune  s²p = [(nA − 1)·sA² + (nB − 1)·sB²] / (nA + nB − 2)
                      = (11 × 0,34943² + 9 × 0,57837²) / 20
                      = (1,34311 + 3,01062) / 20 = 0,217687
erreur standard   SE  = √(s²p × (1/nA + 1/nB)) = √0,217687 × √(1/12 + 1/10)
                      = 0,466568 × 0,428174 = 0,199773
statistique t     t   = (6,5276 − 5,2509) / 0,199773 = 1,276683 / 0,199773 = 6,391
degrés de liberté ddl = 12 + 10 − 2 = 20
IC à 95 %         1,2767 ± t(0,975 ; 20) × SE = 1,2767 ± 2,08596 × 0,199773
                      = 1,2767 ± 0,4167, soit 0,860 à 1,693
```

La valeur exacte de P (bilatérale) est 3,1 × 10⁻⁶ ; Variance l'affiche « <0.0001 » avec le style de P standard.

L'onglet **Résidus** vérifie la normalité des résidus (chaque valeur moins la moyenne de son groupe) : D'Agostino-Pearson K2 = 0,966 (P = 0,6169), Anderson-Darling A2* = 0,254 (P = 0,7316), Shapiro-Wilk W = 0,968 (P = 0,6642) ; la ligne « Passed normality test (alpha = 0.05)? » répond Yes pour les trois. La table de sortie **⊞ Residuals: QQ plot** permet de tracer le graphe quantile-quantile des résidus (bouton **Tracer ces résultats**).

Interprétation prudente :

- la moyenne des knock-out dépasse celle des sauvages de 1,28 unité ; l'intervalle de confiance à 95 % (0,86 à 1,69) indique les valeurs de la vraie différence compatibles avec les données, sous les hypothèses du test (échantillons indépendants, populations gaussiennes de même écart type) ;
- le test F ne montre pas de différence significative entre les variances (P = 0,12), mais cela ne prouve pas qu'elles sont égales : l'écart type des knock-out est 1,66 fois celui des sauvages. Le test de Welch, qui ne suppose pas l'égalité des écarts types (option **Test t de Welch (ET inégaux)**, à choisir de préférence avant de voir les données), donne t = 6,112, ddl = 14,23, P < 0,0001 et un IC à 95 % de 0,8294 à 1,724 : la conclusion ne change pas ;
- les tests de normalité ne détectent pas d'écart à la normalité, mais avec 22 valeurs ils ont peu de puissance : ils ne démontrent pas que les données sont gaussiennes ;
- un P très petit dit que la différence est peu compatible avec l'hypothèse nulle, pas que l'effet est grand ni qu'il a une importance biologique : c'est l'intervalle de confiance qui renseigne sur la taille de l'effet.

Le détail des calculs, des hypothèses et des variantes du test t est dans le chapitre « Comparer des groupes » du tutoriel de statistiques.

### Étape 5 : Montrer la comparaison sur le graphe

1. Revenez au graphe (**Graphes › Table 1**).
2. **Objets › Barres de significativité…** (ou, dans le groupe Annoter du ruban, le bouton des comparaisons puis **Barres de significativité…**).
3. Dans la fenêtre **Barres de significativité** : **Comparaisons issues de** : « Table 1 – Two-Group Comparisons » ; sous **Comparaisons à tracer**, la comparaison « Wild type vs. Knock-out » est cochée, avec son P ; **Afficher** : **Astérisques** (ou **Valeurs P**, précédées du préfixe de **Préfixe des valeurs P**) ; **Taille de police** : 10 pt ; **Barres** : 1 pt. Cliquez **OK**.

Un crochet portant `****` relie les deux groupes. Il suit l'analyse : si les données changent, l'annotation change aussi.

### Étape 6 : Mettre en page

1. **Feuille › Nouvelle planche…** ouvre la fenêtre **Disposer les graphes sur une planche**.
2. Tous les graphes du projet sont cochés ; ici il n'y en a qu'un. Laissez **Lignes** = 1 et **Colonnes** = 1 ; **Paysage** est décochée (page en portrait).
3. Cliquez **Créer la planche**. La feuille « Layout » apparaît dans la section **Planches** et montre la page avec le graphe.

Pour placer d'autres graphes, glissez-les depuis le navigateur sur la page, ou utilisez **Format › Grille des graphes…** (voir le chapitre « Planches, résultats et feuilles de notes »).

### Étape 7 : Exporter

1. Avec la planche affichée, cliquez le bouton **Exporter…** au-dessus de la page (ou **Fichier › Exporter › Cette feuille…**, Ctrl+Maj+E).
2. Dans la fenêtre **Exporter**, laissez **Format** sur **PDF - vectoriel, pour publications** et **Modèle de couleur** sur **Couleur (RVB)**.
3. Cliquez **Exporter…**, choisissez le dossier (le nom proposé est « Layout.pdf ») et enregistrez. La barre d'état confirme « Exporté : » suivi du chemin.

Pour une revue qui demande une image TIFF : **Format** = **TIFF - matriciel, pour revues**, **Résolution (dpi)** : 300 ou 600, **Compression TIFF** = **LZW**, et **Modèle de couleur** = **CMJN (TIFF)** si la revue l'exige. Les options d'export sont détaillées au chapitre « Importer, exporter, imprimer ».

### Étape 8 : Enregistrer

Appuyez sur Ctrl+S. Le projet n'ayant pas encore de nom, la fenêtre d'enregistrement s'ouvre : nommez-le, par exemple « Deux groupes.var ». Table, graphe, analyse, annotation et planche sont enregistrés ensemble ; à la réouverture, l'analyse est recalculée.

### Rédiger le résultat

Une phrase type pour la partie Résultats :

> **Conseil** : « Le niveau d'expression était plus élevé chez les souris knock-out (6,53 ± 0,58, moyenne ± SD, n = 10) que chez les souris sauvages (5,25 ± 0,35, n = 12) ; différence des moyennes 1,28 (IC à 95 % 0,86 à 1,69 ; test t de Student non apparié, bilatéral : t(20) = 6,39, P < 0,0001). » Dans les méthodes, précisez le test (non apparié, variances supposées égales ou correction de Welch), le caractère bilatéral, le seuil alpha et la version de Variance.

### Variante : trois groupes et une ANOVA

Refaites le parcours avec l'exemple **Trois groupes (ANOVA à un facteur)** (« Control », « Treated A », « Treated B », 8 valeurs chacun) et l'analyse **ANOVA à un facteur** avec ses options par défaut. Vous devez obtenir : F = 92,12 avec 2 et 21 degrés de liberté, P < 0,0001, R² = 0,8977 ; test de Brown-Forsythe de l'égalité des variances F = 0,805 (2, 21), P = 0,4604 ; comparaisons multiples de Tukey : Control vs. Treated A, différence −6,905 (IC à 95 % −10,23 à −3,576, P ajusté = 0,0001), Control vs. Treated B, −17,78 (−21,11 à −14,45, P < 0,0001), Treated A vs. Treated B, −10,88 (−14,2 à −7,546, P < 0,0001). L'onglet **Lettres de groupes** attribue les lettres a, b et c (trois groupes tous différents) ; **Objets › Lettres de groupes…** les place sur le graphe.

## Erreurs fréquentes

- **Choisir un type de table qui ne correspond pas à la question.** Le type de table détermine les analyses proposées : deux groupes à comparer vont dans une table **Un facteur**, pas **XY** ; des effectifs (comptages) croisés vont dans une table **Contingence**. Une analyse grisée dans **Choisir une analyse** signale le plus souvent ce problème. En cas de doute, **Analyse › Quel test choisir ?** donne le type de table et la disposition des données. Le type se change après coup dans **Format › Type et format de table…**.
- **Saisir des données appariées dans des lignes différentes.** Pour un test apparié, les deux mesures d'un même sujet doivent être sur la même ligne ; choisissez **Valeurs appariées, un sujet par ligne** dans la fenêtre Démarrer.
- **Taper des nombres qui restent du texte.** Une unité (« 12 mg »), deux séparateurs décimaux ou une lettre font d'une valeur un texte, affiché en rouge et ignoré par les analyses. Corrigez-le dans la cellule.
- **Lire « 1,234 » comme mille deux cent trente-quatre.** La virgule seule est lue comme séparateur décimal : « 1,234 » vaut 1,234. Saisissez les milliers sans séparateur (1234) ou avec une espace (1 234).
- **Oublier d'enregistrer.** La sauvegarde automatique ne remplace pas **Fichier › Enregistrer** : une copie de secours est supprimée quand le projet est fermé normalement, et elle n'est écrite que toutes les 5 minutes par défaut.
- **Remplacer le projet sans le vouloir.** **Fichier › Nouveau projet** et **Fichier › Ouvrir…** remplacent le projet ouvert (après confirmation s'il est modifié). Pour ajouter une table, utilisez **Fichier › Nouvelle table…** ; pour ajouter les feuilles d'un autre fichier, **Fichier › Ajouter des feuilles d’un fichier…**.
- **Annuler au mauvais moment.** Pendant la frappe dans une cellule, Ctrl+Z agit sur le texte de la cellule ; validez d'abord pour annuler une opération du projet.
- **Conclure trop vite.** Un P > 0,05 n'établit pas l'absence de différence, un P < 0,05 ne dit rien de la taille de l'effet ; regardez toujours l'intervalle de confiance et le graphe des données.

## Pour aller plus loin

- Chapitre « L'interface » : menus, ruban, navigateur, Inspecteur, barre d'état, raccourcis et préférences.
- Chapitre « Les tables de données » : les huit types de tables et la saisie en détail.
- Chapitre « Les graphes » : types de graphes et mise en forme.
- Tutoriel de statistiques, chapitres « Choisir une analyse » et « Comparer des groupes ».

Références :

- Motulsky H. *Intuitive Biostatistics: A Nonmathematical Guide to Statistical Thinking*, 4e éd. Oxford University Press, 2018.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson Prentice Hall, 2010.

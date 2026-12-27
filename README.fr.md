<p align="right"><b>Français</b> · <a href="README.md">English</a></p>

<p align="center">
  <img src="crates/variance/assets/variance.png" alt="" width="104">
</p>

<h1 align="center">Variance</h1>

<p align="center">
  <b>Biostatistiques et graphiques scientifiques, dans une application de bureau native écrite en Rust.</b><br>
  Saisir ses données, les analyser, en tirer des figures prêtes à publier : tables, analyses,
  graphes et planches restent liés et se recalculent ensemble.
</p>

<p align="center">
  <a href="https://variance-stats.org/app/?demo&amp;lang=fr"><img src="docs/images/readme/button-try-fr.svg" height="50" alt="Essayer dans le navigateur"></a>&nbsp;&nbsp;<a href="https://github.com/maximedeprince/variance/releases/latest"><img src="docs/images/readme/button-download-fr.svg" height="50" alt="Télécharger Variance"></a><br>
  <sub>Un projet de démonstration s'ouvre en quelques secondes : rien à installer, aucun compte, et vos données restent sur votre ordinateur.</sub>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0--or--later-0F6B78?style=flat-square" alt="Licence GPL-3.0-or-later"></a>
  <img src="https://img.shields.io/badge/Rust-1.89%2B-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.89 ou plus récent">
  <img src="https://img.shields.io/badge/unsafe-interdit-16A34A?style=flat-square" alt="unsafe interdit">
  <a href="validation/REPORT.md"><img src="https://img.shields.io/badge/R%20%C2%B7%20d%C3%A9c.%202026-100%25%20(100%20057)-059669?style=flat-square&logo=r&logoColor=white" alt="Campagne de décembre 2026 contre R et le NIST"></a>
  <a href="validation/PYTHON_REPORT.md"><img src="https://img.shields.io/badge/v%C3%A9rifi%C3%A9%20vs%20Python-100%25%20(61%2F61%20%C2%B7%202%20718%20scripts)-0284C7?style=flat-square&logo=python&logoColor=white" alt="Vérifié contre Python (NumPy/SciPy)"></a>
  <a href="https://doi.org/10.5281/zenodo.24693963"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fzenodo.org%2Fapi%2Frecords%2F24693963&query=%24.doi&label=DOI&color=1682D4&style=flat-square&logo=zenodo&logoColor=white" alt="DOI Zenodo (dernière version)"></a>
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PR-bienvenues-2563EB?style=flat-square" alt="PR bienvenues"></a>
</p>

<p align="center">
  <a href="https://variance-stats.org/fr/"><b>Site</b></a> ·
  <a href="docs/guide/fr/00-index.md"><b>Guide</b></a> ·
  <a href="validation/REPORT.md"><b>Rapport R</b></a> ·
  <a href="validation/PYTHON_REPORT.md"><b>Rapport Python</b></a> ·
  <a href="ARCHITECTURE.md"><b>Architecture</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contribuer</b></a> ·
  <a href="https://github.com/maximedeprince/variance/issues"><b>Issues</b></a>
</p>

<p align="center">
  <a href="https://variance-stats.org/app/?demo&amp;lang=fr"><img src="docs/images/readme/demo.gif" alt="Aperçu animé de Variance : fenêtre Start avec import Prism/Excel, table structurée et Inspector, ajustement non linéaire, résultats d'ANOVA, vérification en 1 clic dans Python, graphe raincloud, planche à quatre graphes, puis interface en français et thème sombre"></a>
</p>

<p align="center"><sub>Tour rapide en 21 secondes du projet de démonstration (cliquez dessus pour ouvrir le même projet dans votre navigateur) : tables structurées, ajustement de courbes, résultats statistiques vérifiés dans R ou Python en 1 clic, graphes raincloud, planches à plusieurs graphes, interface en français et thème sombre.</sub></p>

| **8** | **61** | **104** | **48** | **20** | **0** |
|:-:|:-:|:-:|:-:|:-:|:-:|
| types de tables | analyses statistiques | équations dans la bibliothèque | types de graphes | chapitres de guide, en français et en anglais | écart sur 100 057 comparaisons R et NIST (déc. 2026) |

**Sommaire** : [Essayer en ligne](#essayer-dans-le-navigateur) · [Fonctionnalités](#fonctionnalités) · [Vérifier dans R ou Python](#vérifier-un-résultat-dans-r-ou-python) ·
[Validé contre R](#validé-contre-r) · [Installation et lancement](#installation-et-lancement) ·
[Documentation](#documentation) · [Organisation du code](#organisation-du-code) ·
[Qualité](#qualité) · [Licence](#licence)

## Essayer dans le navigateur

[**Ouvrez Variance en ligne**](https://variance-stats.org/app/?demo&lang=fr) pour
parcourir les tables, les analyses, les courbes ajustées, les figures annotées et les planches
du projet de démonstration, ou [partez d'un projet vide](https://variance-stats.org/app/?lang=fr)
et déposez votre propre fichier sur la page. C'est le même code Rust, compilé en WebAssembly : tout
est calculé sur votre ordinateur, sans serveur, et aucun fichier ne quitte la page.

| Dans le navigateur | Ce que la version de bureau ajoute |
|---|---|
| Tous les types de tables, analyses, équations et graphes | La vérification **dans R** et **dans Python** en un clic (le navigateur enregistre le script, à lancer vous-même) |
| L'ouverture des fichiers `.var`, Excel, CSV, `.prism` et `.pzfx`, et le collage depuis un tableur | Les sauvegardes automatiques, et les préférences gardées d'une session à l'autre |
| Les figures enregistrées en PDF, SVG, PNG, Word ou PowerPoint | Les graphes copiés directement dans Word ou PowerPoint, et l'impression |
| Les projets enregistrés en `.var`, pour continuer dans la version de bureau | Les fichiers liés à une table, et la ligne de commande `variance-cli` |

La première visite télécharge environ 6 Mo. L'interface est conçue pour un ordinateur, avec souris
et clavier. Pour un usage quotidien, téléchargez le paquet pour
[**Windows, macOS ou Linux**](#installation-et-lancement).

## Fonctionnalités

### Des tables pensées pour la statistique

Chaque table a la structure de l'analyse qu'elle prépare. Il en existe huit types : **XY**,
**One factor**, **Two factors**, **Contingency**, **Survival**, **Proportions**,
**Multivariable** et **Nested**. Les réplicats se saisissent côte à côte dans des sous-colonnes, et
des valeurs déjà résumées (moyenne et SD ou SEM, avec ou sans N) s'entrent telles quelles.
L'Inspector, à droite, change le type de la table, le format des X et des Y ou le nombre de
réplicats sans retaper les données.

![Table XY du projet de démonstration : deux jeux de données en triplicats (Control, With antagonist) en fonction du log de la dose ; l'Inspector affiche le type de table, le format des valeurs et les jeux de données](docs/images/readme/table-donnees.png)

- Saisie comme dans un tableur : copier-coller, séries, insertion de lignes et de colonnes,
  point ou virgule décimale au choix.
- Une valeur exclue reste visible sans entrer dans les calculs ; couleurs de cellules et
  format propre de points choisis (**Point Style**).
- 44 jeux de données d'exemple répartis entre les huit types de tables : ce sont celles des exemples du guide, qu'on
  peut refaire pas à pas.
- Import souple et glisser-déposer : CSV, TXT, Excel/ODS simple ou multi-feuilles (`.xlsx`,
  `.xls`, `.xlsb`, `.ods`) et fichiers d'échange XML (`.xml`, `.pzfx`) avec aperçu, filtres,
  dépivotage et liens optionnels vers le fichier source.
- Import Prism : ouvrez ou glissez-déposez un fichier `.prism`, `.prismt` ou `.pzfx` (ou
  n'importez que les feuilles voulues via **Fichier › Importer des données…** / **Fichier › Ajouter
  des feuilles depuis un fichier…**) pour récupérer tables de données (réplicats, titres de
  sous-colonnes, dates, durées, exclusions et niveaux catégoriels), feuilles d’informations (notes
  et constantes) et (pour les archives `.prism`/`.prismt`) un import au mieux des feuilles de
  graphes liées (type de graphe, titres, orientation, légende, titres/échelles/bornes d'axes). Un
  bilan d'import signale les éventuelles tables ou graphes ignorés, renvoie vers le guide de
  transition Prism et propose une création sélective de graphes (**Create Graphs…**).

### Des graphes prêts à publier

Par défaut, chaque table reçoit son graphe, qui suit chacune de ses modifications ; les
régressions y tracent leurs courbes.

<table>
  <tr>
    <td valign="top"><img src="docs/images/readme/graphe-dose-reponse.png" width="400" alt="Deux courbes dose-réponse sigmoïdes ajustées par régression non linéaire, avec barres d'erreur et bandes de confiance"></td>
    <td valign="top"><img src="docs/images/readme/graphe-comparaisons.png" width="400" alt="Nuage de points de trois groupes avec moyenne, erreur type et crochets de comparaisons de Tukey marqués d'astérisques"></td>
  </tr>
  <tr>
    <td align="center"><sub>Régression non linéaire : courbes ajustées, barres d'erreur, bandes de confiance</sub></td>
    <td align="center"><sub>Nuage de points par groupe, moyenne ± SEM, comparaisons de Tukey</sub></td>
  </tr>
  <tr>
    <td valign="top"><img src="docs/images/readme/graphe-barres-erreurs.png" width="400" alt="Barres côte à côte (Male, Female) pour trois doses, moyenne et écart type"></td>
    <td valign="top"><img src="docs/images/readme/graphe-survie.png" width="400" alt="Courbes de survie de Kaplan-Meier en escalier pour deux traitements, avec censures et tableau des effectifs à risque"></td>
  </tr>
  <tr>
    <td align="center"><sub>Barres groupées, moyenne ± SD</sub></td>
    <td align="center"><sub>Survie de Kaplan-Meier et effectifs à risque</sub></td>
  </tr>
  <tr>
    <td valign="top"><img src="docs/images/readme/graphe-bulles.png" width="400" alt="Graphe à bulles poids contre taille : couleur selon le sexe, taille selon l'âge, ellipses de confiance par groupe"></td>
    <td valign="top"><img src="docs/images/readme/graphe-anneau.png" width="400" alt="Graphe en anneau de quatre catégories avec leurs pourcentages"></td>
  </tr>
  <tr>
    <td align="center"><sub>Bulles : couleur selon le sexe, taille selon l'âge, ellipses de confiance</sub></td>
    <td align="center"><sub>Parts d'un tout en anneau</sub></td>
  </tr>
</table>

- **48 types de graphes**, selon le type de table : XY (points, lignes, aires, barres,
  réplicats individuels…), un facteur et emboîté (**SuperPlot** natif pour les réplicats
  biologiques/techniques, **Raincloud plot**, nuages de points, barres, boîtes, violons,
  avant-après, estimation…), deux facteurs (barres côte à côte, empilées ou séparées,
  carte de chaleur, forest plot…), survie, proportions, multivariable (bulles, carte de
  chaleur, dendrogramme).
- **9 préréglages de revues scientifiques** : appliquez en un clic les largeurs de colonnes et la
  typographie recommandées par *Nature* (89 / 183 mm), *Science* (55 / 120 mm), *Cell* (85 /
  174 mm), *PNAS* (87 / 178 mm) et *PLOS* (190,5 mm) depuis **Format Axes**, l'**Inspecteur** ou
  **Format de page…**.
- Accolades de significativité (astérisques ou P) et lettres de groupes tirées des résultats ;
  axes logarithmiques, de probabilité ou coupés ; table « Number at risk » des courbes de
  survie.
- Objets : texte riche avec indices, exposants et commandes LaTeX, formes, arcs, images,
  tables incorporées. Schémas de couleurs, et mise en cohérence de plusieurs graphes sur un
  graphe modèle.
- Un double-clic sur un axe, un jeu de données ou la légende ouvre sa mise en forme ; la
  fenêtre **Graph Type** change le type du graphe, avec un aperçu sur ses données :

<p align="center">
  <img src="docs/images/readme/types-de-graphes.png" width="600" alt="Fenêtre Graph Type : liste Graphs for, onglets (Summaries, Each value, Distributions, Heat map, Forest plot), vignettes des variantes et aperçu du graphe">
</p>

### 61 analyses, recalculées à chaque modification

Une analyse se lance depuis la table (**Analyze**) et crée une feuille de résultats liée :
qu'une valeur change, et les résultats se recalculent, comme les graphes qui en dépendent.
Chaque feuille range ses résultats en onglets, selon l'analyse : tableau principal,
comparaisons multiples, résidus, statistiques descriptives, compte rendu rédigé en phrases.
Ses tables de sortie se représentent ou s'analysent à leur tour. Chaque feuille de résultats
propose en outre **Copier les méthodes** (**Copy Methods**), qui rédige un paragraphe
*Statistical Analysis* prêt pour un manuscrit précisant le test exact, les paramètres, le niveau
de confiance et la version de Variance sur l'ensemble des 61 analyses.

![Feuille de résultats d'une ANOVA à un facteur : F, P, R², tests de Brown-Forsythe et de Bartlett ; onglets ANOVA table, Multiple comparisons, Compact letter display, Residuals, Descriptive statistics, Narrative results ; boutons Copy Methods, Check in R… et Check in Python…](docs/images/readme/resultats-anova.png)

| Famille | Analyses |
|---|---|
| Préparer les données | transformations (dont le changement d'échelle des concentrations), normalisation, soustraction d'une ligne de base et calcul entre colonnes, éclaircissement des lignes, transposition, part du total, détection des valeurs aberrantes, remise en forme des tables, filtrage des lignes et calcul de variables |
| Décrire et explorer | statistiques descriptives, résumés par ligne, corrélation de Pearson, de Spearman ou de Kendall, corrélation partielle, distribution de fréquences, tests de normalité, fréquences observées et attendues, lissage, dérivée et intégrale, aire sous la courbe, analyse en composantes principales, P multiples (FDR) |
| Courbes et régression | régression non linéaire, interpolation sur une courbe étalon, régressions linéaire et logistique simples, courbes de lissage (spline, LOWESS), régressions de Deming et de Passing-Bablok, régressions linéaire et logistique multiples, régressions de Poisson et binomiale négative, modèle de Cox, courbes de fonctions |
| Comparer des groupes | tests t et leurs équivalents non paramétriques, tests à un échantillon, ANOVA à un, deux et trois facteurs, tests t ligne par ligne, test t et ANOVA emboîtés, ANCOVA, équivalence et non-infériorité, tendance de Jonckheere-Terpstra, tables de contingence (Fisher, khi-deux), McNemar, Q de Cochran et tables 2×2 stratifiées (CMH et Breslow-Day) |
| Accord et diagnostic | kappas de Cohen et de Fleiss, ICC, concordance de Lin, Bland-Altman, alpha de Cronbach et oméga de McDonald, courbes ROC et comparaison de DeLong |
| Survie | courbes de Kaplan-Meier et comparaison des courbes |
| Groupements | classification hiérarchique, k-moyennes |
| Simuler | données XY aléatoires, groupes aléatoires, table 2×2 aléatoire, simulations de Monte Carlo |

Quand on hésite entre elles, l'aide **Quel test choisir ?** (**Which Test?**) pose quatre questions
au plus : le but, les groupes, les mêmes sujets ou non, le type de valeurs. Elle donne ensuite
l'analyse et la raison de ce choix, ses réglages, la table qu'il lui faut et les autres choix
possibles, comme la version non paramétrique. Si la table active convient, un bouton ouvre l'analyse
déjà réglée. L'aide ne demande jamais si un test de normalité est « significatif » : le
[chapitre 11 du guide](docs/guide/fr/11-choosing-a-test.md) explique pourquoi. Les recherches trouvent
aussi une analyse par des mots courants, comme « comparer 3 groupes » ou « avant après ».

<p align="center">
  <img src="docs/images/readme/choix-du-test.png" width="600" alt="Fenêtre Which Test? : les quatre réponses données, l'ANOVA à un facteur recommandée avec la raison de ce choix, ses réglages, la table qu'il lui faut, quatre autres choix et le bouton Open the Analysis">
</p>

Les mesures répétées incomplètes et les plans emboîtés passent par un modèle mixte (REML).

### Régression non linéaire

<table>
  <tr>
    <td valign="top"><img src="docs/images/readme/regression-parametres.png" width="400" alt="Fenêtre des réglages de la régression non linéaire : onglets Model, Method, Constrain, Initial values, Compare, Range, Confidence… et bibliothèque d'équations ouverte sur la famille Dose-response: agonists"></td>
    <td valign="top"><img src="docs/images/readme/regression-resultats.png" width="400" alt="Résultats de l'ajustement pour deux jeux de données : Bottom, Top, LogEC50, HillSlope, EC50, erreurs types, intervalles de confiance par profil de vraisemblance, R², somme des carrés, AICc"></td>
  </tr>
  <tr>
    <td align="center"><sub>Choix du modèle dans la bibliothèque d'équations</sub></td>
    <td align="center"><sub>Paramètres, erreurs types, IC par profil de vraisemblance</sub></td>
  </tr>
</table>

- **104 équations** en 15 familles : droites et polynômes, exponentielles, croissance,
  dose-réponse (agonistes, inhibiteurs, autres modèles), liaison à saturation, compétition,
  cinétique de liaison, cinétique et inhibition enzymatiques, pics et distributions,
  fonctions périodiques, modèle linéaire-quadratique, courbes étalons.
- Équations de l'utilisateur, explicites, implicites ou différentielles, enregistrables dans
  le projet.
- Algorithme de Levenberg-Marquardt ; ajustement global avec paramètres partagés entre jeux
  de données ; contraintes et pondérations ; ajustement robuste avec détection des valeurs
  aberrantes (ROUT).
- Intervalles de confiance asymptotiques ou par profil de vraisemblance, bandes de confiance
  et de prédiction, comparaison de modèles (AICc, test F), interpolation d'inconnues sur une
  courbe étalon.

### Vérifier un résultat dans R ou Python

#### Vérifier dans R (les 61 analyses)

Le bouton **Vérifier dans R…** (**Check in R…**) d'une feuille de résultats ouvre un dialogue proposant trois choix :

- **Exécuter dans R maintenant** : détecte automatiquement votre installation locale de R (`PATH`,
  `VARIANCE_RSCRIPT` ou dossiers standards), exécute le script indépendant en arrière-plan et
  affiche directement dans Variance le tableau comparatif ainsi que le verdict.
- **Ouvrir dans R / RStudio** : écrit le script `.R` commenté et le `.csv` dans un dossier temporaire
  et ouvre le script dans votre éditeur R par défaut.
- **Enregistrer script & données…** : enregistre le script R et les données analysées (CSV)
  dans le dossier de votre choix (archivage, matériel
  supplémentaire d'un article).

Les scripts sont en anglais par défaut. Utilisez **Langue du script** pour changer la langue.
Après la comparaison, le script affiche les versions de R et des paquets via `sessionInfo()`.

![Barre d'une feuille de résultats avec les boutons Check in R… et Check in Python…, qui exportent les données analysées (CSV) et un script commenté (R, ou Python avec NumPy et SciPy) qui refait l'analyse avec les mêmes options et compare chaque résultat à celui de Variance](docs/images/readme/check-in-r.png)

Le script refait l'analyse pas à pas avec les fonctions de R (`aov`, `t.test`,
`chisq.test`, `survival::survdiff`…) et les mêmes options, puis place chaque valeur de R à
côté de celle de Variance. Extrait de sa sortie pour l'ANOVA du projet de démonstration :

```text
Comparaison avec Variance

 Grandeur                                  Variance   R            Accord
 F                                         92.12422     92.12422     oui
 P value                                   4.021277e-11 4.021277e-11 oui
 R squared                                 0.897685     0.897685     oui
 Between groups: SS                        1285.528     1285.528     oui
 Brown-Forsythe test: P value              0.4604015    0.4604015    oui
 Bartlett's statistic (corrected)          2.589494     2.589494     oui
 Control vs. Treated A - CI, lower limit   -10.23395    -10.23395    oui
 …

R et Variance concordent sur toutes les valeurs comparées (42 valeurs).
```

L'export couvre **l'ensemble des 61 analyses de Variance** (statistiques descriptives,
comparaisons de deux groupes, tests à un échantillon, ANOVA à un, deux et trois facteurs y compris
mesures répétées, modèles mixtes REML avec pentes aléatoires et structures de covariance AR(1) /
diagonale / non structurée, Kruskal-Wallis, Friedman, corrélation, régression linéaire, Deming,
Passing-Bablok, logistique, de Poisson, binomiale négative, de Cox, non linéaire, interpolation, splines et LOWESS,
ROC, Bland-Altman, concordance de Lin, kappas de Cohen et de Fleiss, corrélation intraclasse
(ICC), contingence, McNemar, survie, ACP, clustering, transformations et simulations). Les paquets
R éventuellement nécessaires (`survival`, `lme4`, `nlme`…) sont indiqués en tête du script.

#### Vérifier dans Python (`NumPy` / `SciPy`, les 61 analyses)

Chaque feuille de résultats sur **l'ensemble des 61 analyses** propose également **Vérifier dans
Python…** (`variance-pyexport`), avec les mêmes trois modes (**Exécuter dans Python maintenant**,
**Ouvrir dans l'éditeur**, **Enregistrer script & données…**), des commentaires FR/EN, l'affichage
des versions Python / `NumPy` / `SciPy` et la comparaison automatique valeur par valeur, des
statistiques descriptives, normalité et valeurs aberrantes aux comparaisons de groupes, ANOVA à un,
deux et trois facteurs (y compris modèle mixte REML à trois facteurs et analyses emboîtées),
corrélation, régressions linéaire simple et multiple, de Poisson, binomiale négative, de Deming, de Passing-Bablok,
logistique, de Cox (Efron/Breslow et résidus de Schoenfeld), régression non linéaire et
interpolation sur courbe étalon, splines et LOWESS, tracé de fonctions, ROC, Bland-Altman,
concordance de Lin, kappas de Cohen et de Fleiss, ICC, contingence et McNemar, survie de
Kaplan-Meier, ACP, clustering hiérarchique et *k*-moyennes, transformations/reformatages et
simulations.

Les options spécialisées que `NumPy` / `SciPy` seuls ne peuvent pas reproduire fidèlement sans
dépendance supplémentaire (modèle mixte REML des mesures répétées à un facteur, ANOVA à deux
facteurs à mesures répétées, données saisies en moyenne, SD et N, ajustements robuste, de Poisson,
pondéré par 1/SD² ou avec élimination ROUT en régression non linéaire) affichent un message clair orientant vers **Vérifier dans R…**.

Les scripts Python générés disposent de leur propre campagne de vérification et de leur propre
workflow CI ([**Verification against Python**](.github/workflows/python-verification.yml)) :
**2 718** scripts exécutés sur les 61 analyses (FR et EN, point et virgule décimale), **86 819**
grandeurs comparées, **0 écart** (voir le rapport dédié
[`validation/PYTHON_REPORT.md`](validation/PYTHON_REPORT.md) et les versions figées dans
[`validation/python/requirements.txt`](validation/python/requirements.txt)).

### Un guide intégré, en français et en anglais

<table>
  <tr>
    <td valign="top"><img src="docs/images/readme/guide-accueil.png" width="400" alt="Accueil du guide intégré : sommaire des chapitres à gauche, recherche, bascule FR / EN et une carte par chapitre avec son résumé et sa durée de lecture"></td>
    <td valign="top"><img src="docs/images/readme/guide-chapitre.png" width="400" alt="Chapitre Ajustement de courbes du tutoriel de statistiques, avec sa table des sections et une formule de somme des carrés"></td>
  </tr>
  <tr>
    <td align="center"><sub>Accueil : une carte par chapitre, recherche, FR / EN</sub></td>
    <td align="center"><sub>Un chapitre du tutoriel de statistiques</sub></td>
  </tr>
</table>

Le guide s'ouvre par F1 (**Aide › Guide utilisateur**). Il réunit un guide de
l'utilisateur en 7 chapitres, de la première table au fichier exporté, et un tutoriel de
statistiques en 13 chapitres : à quoi sert chaque analyse, ses hypothèses, les calculs
exacts de Variance (formules, degrés de liberté, méthode des P et des intervalles), un
exemple recalculé pas à pas et les pièges à éviter. La recherche ignore majuscules et
accents ; l'ensemble représente environ 17 heures de lecture. Les chapitres sont des
fichiers Markdown compilés dans l'application, et se lisent aussi sur GitHub (voir
[Documentation](#documentation)).

### Planches, feuilles de notes et exports

- **Planches** : plusieurs graphes, espaces réservés (*placeholders*), instantanés figés ou
  liés avec échelle, recadrage et rotation libre, tables, images (matricielles ou vectorielles
  `SVG`/`EMF`/`WMF`) et textes enrichis (fractions empilées, radicaux, surlignements) sur une page,
  placés à la souris ou en grille (**Arrange Graphs…**) ; 9 préréglages de revues scientifiques
  accessibles directement dans **Format de page…** ou l'**Inspecteur**.
- **Feuilles de notes** : constantes réutilisables sur les graphes, notes mises en forme (gras,
  italique, indices, couleurs, retraits, tabulations), liens web, import des sections
  `<Info>` et `<Notes>` d'un fichier texte.
- **Exports** : PDF, SVG, EPS, EMF et WMF (vectoriels) ; PNG, JPEG, TIFF (RVB ou CMJN), BMP
  et PCX (matriciels, à la résolution voulue). Tables en CSV, TXT, XML et HTML (avec fenêtre
  d'options et aperçu) ; toute feuille en PDF ; impression ; presse-papiers vectoriel EMF + PNG
  300 dpi sous Windows ; documents Word et PowerPoint avec options complètes.
- **Projets** `.var` (zip et JSON, lisibles et versionnables) et modèles `.vart` ;
  sauvegarde automatique et récupération, annulation multiniveau, feuilles liées,
  feuilles verrouillées.

### Interface native, bilingue EN / FR, claire ou sombre

![La même planche en thème sombre : interface sombre, pages blanches comme à l'impression](docs/images/readme/theme-sombre.png)

L'interface (egui/eframe) est compilée en natif pour **Windows, macOS et Linux** : ruban en groupes
aux icônes vectorielles nettes à toutes les tailles, navigateur du projet, Inspecteur, barre d'état
avec zoom, raccourcis clavier adaptés à la plateforme (`⌘`/`⇧`/`⌥` sous macOS).

- **Bilingue français / anglais à chaud** : détection automatique de la langue du système
  (français sur système FR, anglais sinon) et bascule instantanée sans redémarrage via
  **Affichage › Langue**, **Préférences › Affichage** ou la palette de commandes.
- **Thème clair ou sombre** : bascule en un clic en haut à droite ou via **Affichage › Thème**.
- **Palette de commandes (`Ctrl+K` / `⌘K`)** : recherche floue au clavier des feuilles, commandes,
  analyses compatibles (par leur nom ou par des mots courants), thème et langue.
- **Vérifier les mises à jour… (`Aide › Vérifier les mises à jour…`)** : vérification strictement
  manuelle / opt-in sur GitHub Releases (zéro connexion réseau automatique).

### Scripts et ligne de commande

Les scripts d'automatisation (`ForEach`, `GoTo`, `Regenerate`, `WTable`, `ExportPNG`…)
enchaînent imports, analyses et exports, simulations de Monte Carlo comprises. L'outil
`variance-cli` fait les mêmes traitements sans interface (voir
[Ligne de commande](#ligne-de-commande)).

## Développement et validation

Une grande partie du code de Variance a été générée avec l’aide de l’IA. Le projet vise à maintenir un code source lisible et documenté pour permettre aux personnes qui contribuent au projet ou relisent le code d’examiner l’implémentation des analyses.

Les résultats d’un logiciel scientifique doivent pouvoir être vérifiés de manière indépendante. La suite de tests de Variance compare ses résultats à ceux de R. La fonction **Check in R** exporte les données analysées et un script qui relance l’analyse et indique les versions de R et des paquets utilisés. Les signalements d’écarts sont les bienvenus. Un jeu de données minimal et les paramètres de l’analyse aident à reproduire et à examiner ces écarts.

## Validé contre R

Variance est vérifié par un banc de test différentiel (`crates/variance-validate`). Des
dizaines de milliers de cas sont générés à partir d'une graine : données gaussiennes ou
asymétriques, ex-aequo, valeurs manquantes, très petits effectifs, groupes déséquilibrés,
valeurs proches de 10⁹ ou de l'ordre de 10⁻⁸, survies censurées, tables de contingence
avec cases nulles. Variance les calcule comme dans l'application, R les recalcule avec ses
propres fonctions, puis chaque grandeur est comparée : statistiques, degrés de liberté, P,
estimations, erreurs types, bornes des intervalles. R ne sert que de programme de
référence ; aucun code de R n'est repris dans Variance.

| Campagne générale | 13 décembre 2026 (graine `731204`) | 25 novembre 2026 (graine `2029`) |
|---|---|---|
| Cas | **100 043** (99 997 générés sur 61 analyses, 14 jeux du NIST et 32 cas tirés des jeux de R) | 60 048 : 60 002 générés sur 43 analyses, 14 jeux certifiés du NIST StRD (11 ANOVA, 3 régressions linéaires), 32 cas tirés des jeux de données de R |
| Comparaisons | **100 057** | 60 062 (les jeux du NIST sont comparés à R et à leurs valeurs certifiées, second oracle indépendant de R) |
| Grandeurs comparées | **4 170 582** | 2 702 604 |
| Écarts | **0** (95 955 accords, 4 097 refus mutuels et 5 comparaisons hors couverture de la référence) | **0**, soit un taux d'accord de 100 % |
| Référence | R 4.6.2 ([versions utilisées](validation/REPORT.md)) | R 4.6.2 |

- **Tolérances** : écart relatif de 10⁻⁹ pour les formules fermées, de 10⁻⁶ pour les
  intégrations numériques et les calculs itératifs (étendue studentisée, t multivarié,
  REML), de 10⁻⁵ pour la régression non linéaire, plus un plancher égal au bruit d'arrondi
  de la double précision. Elles ne sont jamais élargies pour faire disparaître un écart :
  chacun est instruit.
- **Défauts corrigés** : le banc a fait corriger 80 défauts de Variance, chacun avec un
  test de régression ([validation/DISCREPANCIES.md](validation/DISCREPANCIES.md)).
- **Sans R** : un échantillon figé de 17 399 cas couvrant **l'ensemble des 61 analyses** (plus la
  vérification en direct des **104 équations** de la bibliothèque) est revérifié par `cargo test`.
  Le workflow **Validation against R** lance une campagne de 3 000 cas à chaque envoi et une
  grande campagne chaque lundi.

Le banc couvre **61 / 61 analyses** ainsi que les **104 équations** intégrées. Le détail par
analyse et par option est dans [validation/REPORT.md](validation/REPORT.md) ; la méthode, les
tolérances et les commandes dans [validation/README.md](validation/README.md).

## Installation et lancement

### Paquets précompilés (Windows, macOS & Linux)

Une version publiée (onglet [**Releases**](https://github.com/maximedeprince/variance/releases/latest),
étiquette `vX.Y.Z`) fournit des paquets prêts à l'emploi pour les trois plateformes ainsi que les
sommes de contrôle `SHA256SUMS.txt` :

| Plateforme | Fichier | Contenu |
|---|---|---|
| **Windows (x64)** | `Variance-<version>-windows-x64.exe` | Application autonome (bibliothèque C liée statiquement, rien à installer) |
| **Windows (x64)** | `Variance-<version>-windows-x64.zip` | Application + `variance-cli.exe` + licences |
| **macOS (Apple Silicon)** | `Variance-<version>-macos-arm64.dmg` | `Variance.app` (avec `variance-cli`) + licences |
| **macOS (Intel)** | `Variance-<version>-macos-x64.dmg` | `Variance.app` (avec `variance-cli`) + licences |
| **Linux (x64)** | `Variance-<version>-linux-x64.tar.gz` | `variance`, `variance-cli`, `variance.desktop`, `install.sh` + licences |
| **Toutes plateformes** | `SHA256SUMS.txt` | Sommes SHA-256 vérifiées de tous les fichiers publiés |

- **Premier lancement sous macOS** : le paquet `.dmg` est signé en *ad-hoc* (non notarié Apple),
  macOS bloque donc son premier lancement. Après avoir glissé `Variance.app` dans `/Applications`,
  ouvrez l'application une fois, puis cliquez sur **Ouvrir quand même** dans **Réglages Système ›
  Confidentialité et sécurité** (jusqu'à macOS 14, un clic droit sur `Variance.app` › **Ouvrir**
  suffit aussi), ou exécutez `xattr -dr com.apple.quarantine /Applications/Variance.app`. Ouvrez
  vos projets via **Fichier › Ouvrir…** ou par glisser-déposer dans la fenêtre de Variance.
- **Lanceur de bureau Linux** : extrayez l'archive et lancez `./install.sh` pour installer
  `variance`, `variance-cli`, l'icône et l'entrée de menu (`variance.desktop`) dans `~/.local/`.

Entre deux versions, chaque envoi sur `main` produit les mêmes fichiers, nommés avec le commit,
dans l'onglet **Actions** (workflow **Release builds**, rubrique **Artifacts**, pendant 7 jours).

### Compiler depuis les sources

Prérequis : [Rust](https://rustup.rs) stable, version 1.89 ou plus récente (édition 2024).
Sous Linux, l'interface graphique a besoin des bibliothèques X11 ou Wayland habituelles, et
les boîtes de dialogue de fichiers passent par le portail XDG (`xdg-desktop-portal`).

```bash
cargo build --release
```

Les exécutables sont produits dans `target/release/` :

| Exécutable | Rôle |
|---|---|
| `variance` | application graphique |
| `variance-cli` | traitements par lots, sans interface |

La version pour le navigateur se compile dans `target/web`, un dossier statique que n'importe quel
serveur web peut servir. Il faut la cible WebAssembly et la commande `wasm-bindgen` de la version
inscrite dans `Cargo.lock` :

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sh crates/variance/web/build.sh
python -m http.server --directory target/web   # puis ouvrir http://localhost:8000/?demo
```

### Premier lancement

```bash
cargo run --release -p variance
```

La fenêtre Start propose de créer une table de l'un des huit types, choisi sur des cartes
selon son usage, vide ou remplie de données d'exemple, avec son graphe ; d'ouvrir un projet ou le projet de démonstration
(**Aide › Ouvrir le projet de démonstration**, qui présente chaque type de table, des analyses typiques, des
graphes annotés et une planche) ; de trouver la bonne analyse en quelques questions
(**Quel test choisir ?**) ; et d'ouvrir le guide.

<p align="center">
  <img src="docs/images/readme/accueil.png" width="700" alt="Fenêtre Start : cartes des huit types de tables, réglages du type XY, aperçu de la table et de son graphe, boutons pour ouvrir un fichier, le projet de démonstration, l'aide au choix du test et le guide">
</p>

Un fichier passé en argument est ouvert au démarrage (`variance projet.var`). Pour la
documentation et les vérifications visuelles, l'application peut aussi enregistrer une
capture de sa fenêtre puis se fermer ; `--dialog` ouvre en plus une fenêtre (`analyze`,
`graph-type`, `guide:fr:17`…) et `--zoom` agrandit l'interface comme `Ctrl+=`, pour des
figures plus nettes :

```bash
variance --screenshot capture.png --demo --theme light --sheet "Graph:Three groups" --size 1440x900
# la même mise en page de 1440 × 900 points, dessinée à 1,5 pixel par point
variance --screenshot capture.png --demo --theme light --sheet "Graph:Three groups" --size 2160x1350 --zoom 1.5
```

### Ligne de commande

```bash
variance-cli demo ./demo                          # projet de démonstration + graphes en PNG
variance-cli info projet.var                     # liste des feuilles
variance-cli recalc projet.var --save            # recalcule toutes les analyses
variance-cli export projet.var all ./figures --format pdf
variance-cli export projet.var "Dose-response" figure.png --dpi 600
variance-cli export projet.var "About this demo" notes.pdf  # toute feuille en PDF
variance-cli table projet.var "Table 1" donnees.csv
variance-cli run analyse.vrs --project projet.var --save resultat.var
variance-cli convert donnees.pzfx projet.var
variance-cli analyses                             # catalogue des analyses
variance-cli equations                            # bibliothèque d'équations
```

## Documentation

Le guide est affiché dans l'application ; ses chapitres se lisent aussi ici :

| | Français | English |
|---|---|---|
| | [Accueil du guide](docs/guide/fr/00-index.md) | [Guide home](docs/guide/en/00-index.md) |
| **Guide de l'utilisateur** | | |
| 1 | [Premiers pas](docs/guide/fr/01-getting-started.md) | [Getting started](docs/guide/en/01-getting-started.md) |
| 2 | [L'interface](docs/guide/fr/02-interface.md) | [The interface](docs/guide/en/02-interface.md) |
| 3 | [Les tables de données](docs/guide/fr/03-data-tables.md) | [Data tables](docs/guide/en/03-data-tables.md) |
| 4 | [Les graphes](docs/guide/fr/04-graphs.md) | [Graphs](docs/guide/en/04-graphs.md) |
| 5 | [Planches, résultats et feuilles de notes](docs/guide/fr/05-layouts-results-info.md) | [Layouts, results and notes sheets](docs/guide/en/05-layouts-results-info.md) |
| 6 | [Importer, exporter, imprimer](docs/guide/fr/06-import-export-print.md) | [Import, export, print](docs/guide/en/06-import-export-print.md) |
| 7 | [Vous venez de GraphPad Prism ?](docs/guide/fr/07-prism-transition.md) | [Coming from GraphPad Prism?](docs/guide/en/07-prism-transition.md) |
| **Tutoriel de statistiques** | | |
| 1 | [Principes de statistique](docs/guide/fr/10-statistics-principles.md) | [Principles of statistics](docs/guide/en/10-statistics-principles.md) |
| 2 | [Choisir une analyse](docs/guide/fr/11-choosing-a-test.md) | [Choosing an analysis](docs/guide/en/11-choosing-a-test.md) |
| 3 | [Traitement des données](docs/guide/fr/12-data-processing.md) | [Data processing](docs/guide/en/12-data-processing.md) |
| 4 | [Décrire et explorer](docs/guide/fr/13-describing-and-exploring.md) | [Describing and exploring](docs/guide/en/13-describing-and-exploring.md) |
| 5 | [Comparer des groupes](docs/guide/fr/14-comparing-groups.md) | [Comparing groups](docs/guide/en/14-comparing-groups.md) |
| 6 | [Tables de contingence](docs/guide/fr/15-contingency-tables.md) | [Contingency tables](docs/guide/en/15-contingency-tables.md) |
| 7 | [Corrélation et régression](docs/guide/fr/16-correlation-regression.md) | [Correlation and regression](docs/guide/en/16-correlation-regression.md) |
| 8 | [Ajustement de courbes](docs/guide/fr/17-curve-fitting.md) | [Curve fitting](docs/guide/en/17-curve-fitting.md) |
| 9 | [Analyse de survie](docs/guide/fr/18-survival.md) | [Survival analysis](docs/guide/en/18-survival.md) |
| 10 | [Comparaison de méthodes et courbes ROC](docs/guide/fr/19-method-comparison-roc.md) | [Method comparison and ROC curves](docs/guide/en/19-method-comparison-roc.md) |
| 11 | [Analyses multivariées](docs/guide/fr/20-multivariate.md) | [Multivariate analyses](docs/guide/en/20-multivariate.md) |
| 12 | [Simulation](docs/guide/fr/21-simulation.md) | [Simulation](docs/guide/en/21-simulation.md) |
| 13 | [Accord entre évaluateurs et fiabilité](docs/guide/fr/22-agreement-reliability.md) | [Agreement between raters and reliability](docs/guide/en/22-agreement-reliability.md) |

Autres documents :

- [ARCHITECTURE.md](ARCHITECTURE.md) : conception, flux de données, points
  d'extension (ajouter une analyse, un type de graphe, une équation, une commande de script).
- [docs/STATUS.md](docs/STATUS.md) : état de la version, architecture, périmètre et limites connues.
- [validation/README.md](validation/README.md), [validation/REPORT.md](validation/REPORT.md)
  et [validation/DISCREPANCIES.md](validation/DISCREPANCIES.md) : le banc de validation contre R
  (61 analyses + NIST StRD), le rapport de la dernière grande campagne et les écarts instruits.
- [validation/PYTHON_REPORT.md](validation/PYTHON_REPORT.md) et
  [validation/python/requirements.txt](validation/python/requirements.txt) : le rapport indépendant
  de vérification contre Python (`NumPy` / `SciPy`) pour **Vérifier dans Python…** (les 61
  analyses).

## Organisation du code

Le dépôt est un workspace Cargo de **treize crates**, chacune avec une responsabilité unique
(détails dans [ARCHITECTURE.md](ARCHITECTURE.md)) :

| Crate | Rôle |
|---|---|
| `variance-stats` | numérique et statistiques pures (lois, tests, régressions, survie, clustering) |
| `variance-expr` | langage d'équations (explicites, implicites, différentielles) et génération de fonctions R / Python |
| `variance-core` | modèle de données : projet, feuilles, tables, graphes, planches (avec 9 préréglages revues), annulation |
| `variance-analysis` | catalogue des 61 analyses, générateur **Copier les méthodes** et bibliothèque de 104 équations |
| `variance-render` | rendu des graphes (48 types), planches et pages imprimées ; exports PDF/SVG/EPS/EMF/WMF/PNG/JPEG/TIFF/BMP/PCX |
| `variance-io` | format de projet, import/export (dont `.pzfx` et `.prism`/`.prismt` avec graphes liés au mieux), documents Word et PowerPoint |
| `variance-script` | analyse et exécution des scripts |
| `variance-rexport` | export d'une analyse pour R (**Vérifier dans R…**, les 61 analyses) : données CSV et script R commenté avec comparaison automatique |
| `variance-pyexport` | export d'une analyse pour Python `NumPy` / `SciPy` (**Vérifier dans Python…**, les 61 analyses) : données CSV et script `.py` commenté avec comparaison automatique |
| `variance-engine` | façade applicative : session, recalcul, historique, hôte de scripts, helpers multi-OS |
| `variance-cli` | outil en ligne de commande |
| `variance` | interface graphique native (egui/eframe), bilingue EN / FR à chaud (`i18n`), palette de commandes (`Ctrl+K`) |
| `variance-validate` | banc de validation différentielle contre R et les valeurs certifiées du NIST (non publié) |

## Qualité

```bash
cargo test --workspace                     # plus de 400 tests (unitaires, UI headless, 17 399 cas R figés)
cargo clippy --workspace --all-targets     # aucun avertissement attendu
cargo fmt --all --check                    # formatage standard (rustfmt.toml)
```

Les tests vont du calcul isolé au parcours de bout en bout, en passant par l'interface
pilotée à la souris et au clavier et par l'échantillon figé du banc de validation contre R.
Le code n'utilise aucun bloc `unsafe` (`unsafe_code = "forbid"` pour tout le workspace).
Une erreur dans une analyse est capturée et affichée sur la feuille de résultats : elle ne
peut ni faire planter l'application ni corrompre le projet.

## Compilation automatique (GitHub Actions)

Les workflows sont dans `.github/workflows/` :

| Workflow | Déclenchement | Résultat |
|---|---|---|
| **CI** (`ci.yml`) | envoi sur `main`, pull request, à la demande | formatage (`cargo fmt --check`), Clippy (avertissements refusés, version navigateur comprise), tous les tests (Windows, macOS, Linux) |
| **GitHub Pages** (`pages.yml`) | envoi sur `main`, pull request, après une publication, à la demande | [site](https://variance-stats.org/fr/) et version pour le navigateur |
| **Release builds** (`release.yml`) | envoi sur `main`, étiquette `vX.Y.Z`, à la demande | exécutables Windows x64, macOS arm64/x64 (`.dmg`) et Linux x64 (`.tar.gz`) + `SHA256SUMS.txt` ; version GitHub pour une étiquette |
| **Dependency audit** (`audit.yml`) | changement des dépendances, chaque lundi, à la demande | cargo-deny (`deny.toml`) : vulnérabilités connues (base RustSec), licences, provenance des crates |
| **Workflow lint** (`actionlint.yml`) | changement d'un workflow | vérification des workflows par actionlint |
| **Validation against R** (`validation.yml`) | voir [validation/README.md](validation/README.md) | comparaison différentielle des 61 analyses avec R 4.6.2 |
| **Verification against Python** (`python-verification.yml`) | envoi sur `main`, PR, chaque lundi, à la demande | exécution et vérification des scripts `NumPy` / `SciPy` exportés sur les 61 analyses ([rapport](validation/PYTHON_REPORT.md)) |

« À la demande » : onglet **Actions**, choisir le workflow, puis **Run workflow**. Un envoi
qui ne touche que la documentation Markdown ne relance ni la CI ni la compilation, sauf le
guide (`docs/guide/fr`, `docs/guide/en`), compilé dans l'application.

**Paquets d'un commit.** Page de l'exécution de **Release builds** (onglet **Actions**),
rubrique **Artifacts**, pendant 7 jours :

- `Variance-<version>-<commit>-windows-x64.exe` et `.zip` : exécutable autonome Windows et archive complète (`variance-cli.exe` + licences) ;
- `Variance-<version>-<commit>-macos-arm64.dmg` et `macos-x64.dmg` : paquets `Variance.app` Apple Silicon et Intel ;
- `Variance-<version>-<commit>-linux-x64.tar.gz` : archive Linux (`variance`, `variance-cli`, `variance.desktop`, `install.sh`, licences) ;
- `SHA256SUMS-*.txt` : sommes SHA-256 par plateforme (fusionnées et vérifiées dans `SHA256SUMS.txt` lors d'une publication).

Sous Windows, la bibliothèque d'exécution C est liée aux exécutables (`+crt-static`) : ils n'ont pas
besoin du redistribuable Visual C++.

**Publier une version.** Mettez le numéro dans `Cargo.toml` (`[workspace.package]`),
validez et envoyez, puis envoyez l'étiquette du même numéro :

```bash
git tag v0.4.1
git push origin v0.4.1
```

**Release builds** vérifie que l'étiquette correspond à la version, relance la CI multi-OS, compile
pour Windows, macOS et Linux, contrôle les sommes SHA-256, puis crée la version GitHub avec tous
les paquets et `SHA256SUMS.txt` (un numéro à suffixe, `0.4.1-rc.1`, est publié en préversion).
**Run workflow** sur l'étiquette (« Use workflow from » › **Tags**) republie les fichiers
d'une version existante.

**Entretien.** Les workflows utilisent Rust 1.92.0 (variable `RUSTUP_TOOLCHAIN` de chaque
workflow qui compile), la version avec laquelle le projet est développé : un
nouveau compilateur ne peut pas faire échouer une compilation à lui seul. Les actions sont
figées par l'empreinte de leur commit ; chaque mois, Dependabot propose une pull request
groupée pour les actions et une pour `Cargo.lock` (versions compatibles seulement). Sur un
dépôt privé, les minutes des runners Windows comptent double dans le quota d'Actions, et
les fichiers joints aux exécutions (environ 40 Mo par compilation) occupent son stockage.

## Citer Variance

Si vous utilisez Variance dans une publication, vous pouvez le citer via son DOI de concept
Zenodo permanent (**[10.5281/zenodo.24693963](https://doi.org/10.5281/zenodo.24693963)**, qui
pointe toujours vers la dernière version et répertorie le DOI propre à chaque version archivée), ou
utiliser le bouton **Cite this repository** de GitHub alimenté par [`CITATION.cff`](CITATION.cff) :

```bibtex
@software{deprince_variance,
  author    = {Deprince, Maxime},
  title     = {Variance},
  publisher = {Zenodo},
  doi       = {10.5281/zenodo.24693963},
  url       = {https://doi.org/10.5281/zenodo.24693963}
}
```

## Contribuer

Les contributions, signalements de bugs, propositions d'amélioration et *pull requests* sont les
bienvenus ! N'hésitez pas à [ouvrir une issue](https://github.com/maximedeprince/variance/issues)
ou à proposer une PR après avoir consulté [**CONTRIBUTING.md**](CONTRIBUTING.md).

## Licence

© 2026 Les contributeurs de Variance.

Variance est un logiciel libre distribué sous **licence publique générale GNU, version 3 ou
ultérieure (GPL-3.0-or-later)** ([LICENSE](LICENSE)). Vous pouvez l'utiliser, l'étudier, le
partager et le modifier librement selon les termes de la GPLv3+, garantissant que Variance et
ses versions dérivées restent libres et gratuits.

Sauf mention contraire, toute contribution proposée pour être incluse dans le projet est
placée sous licence GPL-3.0-or-later, sans condition supplémentaire.

Les composants open source utilisés par Variance, et la police DejaVu Sans intégrée aux
programmes, gardent leur propre licence ; leur liste et leurs textes sont joints aux
exécutables publiés (`THIRD-PARTY-LICENSES.html`).

GraphPad Prism est une marque déposée de GraphPad Software, LLC. Variance est un projet open
source indépendant, sans affiliation avec GraphPad Software.

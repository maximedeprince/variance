# Vous venez de GraphPad Prism ?

Cette fiche indique comment transférer vos données, retrouver vos commandes habituelles et vérifier une analyse recréée dans Variance.

## Retrouver ses commandes habituelles

| Ce que vous voulez faire | Où le faire dans Variance |
|---|---|
| Créer une table Column ou Grouped | Dans **Feuille › Nouvelle table…**, choisissez **Un facteur** pour un groupe par colonne ou **Deux facteurs** pour des conditions réparties en lignes et en colonnes. |
| Créer une table XY | Choisissez **XY**, puis les formats de X et de Y. Utilisez une ligne par valeur de X et placez les réplicats de Y dans les sous-colonnes adjacentes d’un même jeu de données. |
| Saisir des effectifs ou des données de survie | Choisissez **Contingence** pour des effectifs par groupe et par issue. Choisissez **Survie** pour un temps et un indicateur d’événement par sujet (1 = événement, 0 = censuré). |
| Exclure ou réintégrer une valeur | Sélectionnez les cellules numériques, puis **Édition › Exclure ou inclure des valeurs** (Ctrl+Maj+D). Une valeur exclue reste visible avec un astérisque et est écartée des analyses et des graphes. |
| Changer le type d’une table après import | Ouvrez la table et cliquez sur **Formater la table…** au-dessus de la grille (ou dans l’inspecteur à droite), puis choisissez le nouveau **Type de table** (par exemple basculer une table **XY** à colonne X vide en **Deux facteurs** sans rien recopier). |
| Créer les graphes des tables importées | Cliquez sur **Créer des graphes…** (ou **Nouveau graphe…** s’il n’y a qu’une table) dans le bilan d’import, sur **Feuille › Graphes pour les tables…**, ou sur **Graphe** au-dessus d’une table. Variance suggère un type de graphe adapté par table sans en générer automatiquement à l’aveugle. |
| Lancer une analyse | Ouvrez la table source et cliquez sur **Analyser…** au-dessus de la grille. Choisissez l’analyse, vérifiez les jeux de données sélectionnés et les paramètres, puis cliquez sur **OK**. |
| Modifier une analyse déjà lancée | Ouvrez sa feuille de résultats, puis cliquez sur **Paramètres…** (Ctrl+Maj+A). Utilisez **Format › Données analysées…** pour modifier les jeux de données analysés. |
| Formater les axes | Double-cliquez sur un axe pour ouvrir son onglet dans **Formater les axes**. Désactivez la plage et l’espacement automatiques pour saisir vos limites ou votre intervalle de graduation. |
| Assembler une planche | Créez vos graphes. Ouvrez **Feuille › Nouvelle planche…**, choisissez vos graphes dans **Disposer les graphes sur une planche**, puis ajustez leur position sur la page. |

[En savoir plus sur les formats de tables](03-data-tables.md)

## Transférer ses données

| Source | Étapes | Points à vérifier |
|---|---|---|
| Projet **.prism** / **.prismt** | **Fichier › Ouvrir…** (ou glisser-déposer sur Variance) ouvre toutes les tables prises en charge, les feuilles d’informations et, au mieux, les feuilles de graphes liées dans un projet sans titre ; **Fichier › Importer des données…** ou **Fichier › Ajouter des feuilles d’un fichier…** permet de ne sélectionner que les feuilles voulues dans le projet ouvert. | Consultez le bilan d’import (qui signale les éventuelles tables ou graphes ignorés/non liés), vérifiez les valeurs, titres, sous-colonnes, exclusions ainsi que les types et axes des graphes importés (type, titres, orientation, légende, titres/échelles/bornes d’axes), puis enregistrez en **.var**. Les analyses, résultats et mises en page Prism restent dans le fichier source. |
| Fichier d’échange **.pzfx** | **Fichier › Ouvrir…** (ou glisser-déposer) crée un projet à partir des tables et feuilles d’informations importées ; **Fichier › Importer des données…** ou **Fichier › Ajouter des feuilles d’un fichier…** permet de ne choisir que certaines feuilles à ajouter au projet ouvert. | Consultez le bilan d’import, vérifiez valeurs, titres, titres de sous-colonnes, dates/durées, niveaux catégoriels, exclusions, notes et constantes, puis enregistrez en **.var**. Les analyses, résultats, graphes et mises en page Prism restent dans le fichier source. |
| **CSV** exporté depuis Prism | Exportez une table de données et importez-la via **Fichier › Importer des données…**, puis vérifiez l’aperçu dans **Affichage** et réglez la destination dans **Placement**. | Le CSV contient les valeurs et les libellés inclus à l’export. Vérifiez quelle ligne contient les titres et où vont les colonnes de X, les libellés de ligne et les réplicats. |
| Presse-papiers **Excel** | Copiez les cellules dans Excel et cliquez sur la première cellule de destination dans Variance. Collez avec Ctrl+V ou utilisez **Édition › Collage spécial…** (Ctrl+Maj+V) pour vérifier les titres, le séparateur et les valeurs manquantes. | Incluez les en-têtes si vous comptez les importer. Vérifiez l’emplacement des cellules vides et des réplicats. |

Si une table `.prism` particulière utilise un codage de colonne ancien ou non reconnu (par exemple d’anciens identifiants de catégories), le bilan d’import l’indique ; exportez cette table depuis Prism en CSV ou en `.pzfx`. Avant de comparer des résultats, vérifiez les groupes sélectionnés, les données manquantes, les exclusions et les options du test.

[Lire le guide d’import et d’export](06-import-export-print.md)

## Vérifier l’analyse

- **Enregistrez un projet .var.** Variance stocke le projet modifiable dans une archive ZIP avec du JSON. Conservez le fichier source à côté du projet si vous devez revenir à l’original.
- **Vérifiez les options statistiques.** Pour Mann–Whitney, la feuille de résultats indique si la p-value est exacte ou approchée. Avec l’approximation normale, **Mann-Whitney : appliquer la correction de continuité** règle la correction de continuité et est décochée par défaut. Pour comparer des p-values, vérifiez la méthode, le choix unilatéral ou bilatéral et la présence d’ex æquo.
- **Vérifiez dans R ou Python.** Utilisez **Vérifier dans R…** ou **Vérifier dans Python…** (tous deux couvrent les 61 analyses ; Python utilise NumPy/SciPy) depuis la feuille de résultats pour exécuter la vérification directement dans Variance ou enregistrer le CSV associé et le script autonome. Le script relance l’analyse, compare les résultats et indique les versions utilisées (`sessionInfo()` dans R ; versions de Python/NumPy/SciPy dans Python).

## Éviter les problèmes courants d’import et d’export

- **Virgules décimales.** Choisissez **Point-virgule** si le fichier sépare ses champs par des points-virgules. Dans un champ, Variance lit automatiquement `12,5` comme un nombre, sans réglage décimal supplémentaire à l’import. Vérifiez l’aperçu dans **Affichage**.
- **Réplicats.** Placez les valeurs répétées de Y d’une même condition dans les sous-colonnes d’un jeu de données. Créez un jeu distinct par condition. Utilisez le format moyenne et erreur si vos données sont déjà résumées.
- **Export des figures.** Depuis le graphe ou la planche, utilisez **Fichier › Exporter › Cette feuille…** et choisissez PDF ou SVG si le document de destination accepte les figures vectorielles. Vérifiez les polices et les dimensions dans le fichier exporté.

---

GraphPad Prism est une marque déposée de GraphPad Software. Variance est un projet open source indépendant, sans affiliation avec GraphPad Software.

# Vous venez de GraphPad Prism ?

Cette fiche indique comment transférer vos données, retrouver vos commandes habituelles et vérifier une analyse recréée dans Variance.

## Retrouver ses commandes habituelles

| Ce que vous voulez faire | Où le faire dans Variance |
|---|---|
| Créer une table Column ou Grouped | Dans **Sheet › New Table…**, choisissez **One factor** pour un groupe par colonne ou **Two factors** pour des conditions réparties en lignes et en colonnes. |
| Créer une table XY | Choisissez **XY**, puis les formats de X et de Y. Utilisez une ligne par valeur de X et placez les réplicats de Y dans les sous-colonnes adjacentes d’un même jeu de données. |
| Saisir des effectifs ou des données de survie | Choisissez **Contingency** pour des effectifs par groupe et par issue. Choisissez **Survival** pour un temps et un indicateur d’événement par sujet (1 = événement, 0 = censuré). |
| Exclure ou réintégrer une valeur | Sélectionnez les cellules numériques, puis **Edit › Exclude or Include Values** (Ctrl+Maj+D). Une valeur exclue reste visible avec un astérisque et est écartée des analyses et des graphes. |
| Changer le type d’une table après import | Ouvrez la table et cliquez sur **Format Table…** au-dessus de la grille (ou dans l’inspecteur à droite), puis choisissez le nouveau **Table type** (par exemple basculer une table **XY** à colonne X vide en **Two factors** sans rien recopier). |
| Créer les graphes des tables importées | Cliquez sur **Create Graphs…** (ou **New Graph…** s’il n’y a qu’une table) dans le bilan d’import, sur **Sheet › Graphs for Tables…**, ou sur **Graph** au-dessus d’une table. Variance suggère un type de graphe adapté par table sans en générer automatiquement à l’aveugle. |
| Lancer une analyse | Ouvrez la table source et cliquez sur **Analyze…** au-dessus de la grille. Choisissez l’analyse, vérifiez les jeux de données sélectionnés et les paramètres, puis cliquez sur **OK**. |
| Modifier une analyse déjà lancée | Ouvrez sa feuille **Results**, puis cliquez sur **Settings…** (Ctrl+Maj+A). Utilisez **Format › Analyzed Data…** pour modifier les jeux de données analysés. |
| Formater les axes | Double-cliquez sur un axe pour ouvrir son onglet dans **Format Axes**. Désactivez la plage et l’espacement automatiques pour saisir vos limites ou votre intervalle de graduation. |
| Assembler une planche | Créez vos graphes. Ouvrez **Sheet › New Layout…**, choisissez vos graphes dans **Arrange Graphs on a Layout**, puis ajustez leur position sur la page. |

[En savoir plus sur les formats de tables](03-data-tables.md)

## Transférer ses données

| Source | Étapes | Points à vérifier |
|---|---|---|
| Projet **.prism** / **.prismt** | **File › Open…** (ou glisser-déposer sur Variance) ouvre toutes les tables prises en charge, les feuilles d’informations et les feuilles de graphes liées dans un projet sans titre ; **File › Import Data…** ou **File › Add Sheets from a File…** permet de ne sélectionner que les feuilles voulues dans le projet ouvert. | Consultez le bilan d’import (qui signale aussi les éventuelles tables ignorées), vérifiez les valeurs, titres, sous-colonnes, exclusions ainsi que les types et axes des graphes importés, puis enregistrez en **.var**. Les analyses, résultats et mises en page Prism restent dans le fichier source. |
| Fichier d’échange **.pzfx** | **File › Open…** (ou glisser-déposer) crée un projet à partir des tables et feuilles d’informations importées ; **File › Import Data…** ou **File › Add Sheets from a File…** permet de ne choisir que certaines feuilles à ajouter au projet ouvert. | Consultez le bilan d’import, vérifiez valeurs, titres, titres de sous-colonnes, dates/durées, niveaux catégoriels, exclusions, notes et constantes, puis enregistrez en **.var**. Les analyses, résultats, graphes et mises en page Prism restent dans le fichier source. |
| **CSV** exporté depuis Prism | Exportez une table de données et importez-la via **File › Import Data…**, puis vérifiez l’aperçu dans **View** et réglez la destination dans **Placement**. | Le CSV contient les valeurs et les libellés inclus à l’export. Vérifiez quelle ligne contient les titres et où vont les colonnes de X, les libellés de ligne et les réplicats. |
| Presse-papiers **Excel** | Copiez les cellules dans Excel et cliquez sur la première cellule de destination dans Variance. Collez avec Ctrl+V ou utilisez **Edit › Paste Special…** (Ctrl+Maj+V) pour vérifier les titres, le séparateur et les valeurs manquantes. | Incluez les en-têtes si vous comptez les importer. Vérifiez l’emplacement des cellules vides et des réplicats. |

Si une table `.prism` particulière utilise un codage de colonne ancien ou non reconnu (par exemple d’anciens identifiants de catégories), le bilan d’import l’indique ; exportez cette table depuis Prism en CSV ou en `.pzfx`. Avant de comparer des résultats, vérifiez les groupes sélectionnés, les données manquantes, les exclusions et les options du test.

[Lire le guide d’import et d’export](06-import-export-print.md)

## Vérifier l’analyse

- **Enregistrez un projet .var.** Variance stocke le projet modifiable dans une archive ZIP avec du JSON. Conservez le fichier source à côté du projet si vous devez revenir à l’original.
- **Vérifiez les options statistiques.** Pour Mann–Whitney, la feuille de résultats indique si la p-value est exacte ou approchée. Avec l’approximation normale, **Mann-Whitney: apply continuity correction** règle la correction de continuité et est décochée par défaut. Pour comparer des p-values, vérifiez la méthode, le choix unilatéral ou bilatéral et la présence d’ex æquo.
- **Vérifiez dans R.** Utilisez **Check in R…** depuis la feuille de résultats pour enregistrer le CSV associé et le script autonome. Le script relance l’analyse, compare les résultats et indique les versions de R et des paquets avec `sessionInfo()`.

## Éviter les problèmes courants d’import et d’export

- **Virgules décimales.** Choisissez **Semicolon** si le fichier sépare ses champs par des points-virgules. Dans un champ, Variance lit automatiquement `12,5` comme un nombre, sans réglage décimal supplémentaire à l’import. Vérifiez l’aperçu dans **View**.
- **Réplicats.** Placez les valeurs répétées de Y d’une même condition dans les sous-colonnes d’un jeu de données. Créez un jeu distinct par condition. Utilisez le format moyenne et erreur si vos données sont déjà résumées.
- **Export des figures.** Depuis le graphe ou la planche, utilisez **File › Export › This Sheet…** et choisissez PDF ou SVG si le document de destination accepte les figures vectorielles. Vérifiez les polices et les dimensions dans le fichier exporté.

---

GraphPad Prism est une marque déposée de GraphPad Software. Variance est un projet open source indépendant, sans affiliation avec GraphPad Software.

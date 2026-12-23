# Guide de Variance

Bienvenue dans le guide de Variance, logiciel de biostatistiques et de graphiques
scientifiques. Ce guide a deux parties :

- le **guide de l'utilisateur**, qui explique le logiciel tâche par tâche : saisir des
  données, faire des graphes, les mettre en page, importer, exporter, imprimer ;
- le **tutoriel de statistiques**, qui présente chaque analyse proposée par Variance :
  à quoi elle sert, quand l'utiliser, ses hypothèses, comment la lancer, les calculs
  effectués, comment lire et rédiger les résultats, et les pièges à éviter.

Le tutoriel décrit exactement ce que calcule Variance : formules, degrés de liberté,
méthode de calcul des P et des intervalles de confiance, corrections appliquées. Il
s'appuie sur des ouvrages et articles de référence, cités à la fin de chaque chapitre.

## Comment utiliser ce guide

- La **page d'accueil** présente chaque chapitre sur une carte (numéro, résumé, durée de
  lecture) : cliquez sur une carte pour ouvrir le chapitre.
- Le **sommaire** à gauche liste les chapitres ; cliquez sur un chapitre pour l'ouvrir et
  sur l'une de ses sections pour y aller directement. Pendant la lecture, la section
  affichée y est marquée.
- La **recherche** (en haut) trouve un mot dans tout le guide, sans tenir compte des
  majuscules ni des accents : les passages trouvés sont groupés par chapitre, et un clic
  ouvre la section du passage.
- Les trois boutons à gauche de la recherche ramènent à l'accueil du guide et à la page
  précédente ou suivante, comme dans un navigateur.
- **FR / EN** change la langue du guide ; Variance retient votre choix.
- Les cartes en bas de chaque chapitre mènent au chapitre précédent et au suivant ; le
  trait bleu en haut de la page montre où en est la lecture.
- Le guide s'ouvre par **Aide › Guide d’utilisation** (touche F1, ou le bouton d'aide à
  droite de la barre de menus), par le bouton **Guide** de la fenêtre Démarrer,
  par **Aide › Tutoriel de statistiques** et par **Aide › Ajustement de courbes**.

## Conventions

- L'interface de Variance existe en français et en anglais (bascule immédiate par **Affichage › Langue** / **View › Language** ou dans les préférences). Dans ce guide, les noms de menus, boutons, fenêtres, onglets et options sont écrits en gras, sous le nom qu’ils portent dans l’interface en français : **Analyse › Comparer des groupes › Comparaisons de deux groupes** désigne le menu Analyse, son sous-menu Comparer des groupes, puis la commande. Là où cette interface affiche de l’anglais (tableaux de résultats et leurs résumés, noms donnés aux nouvelles feuilles, contenu des données d’exemple, noms des palettes, noms propres), le guide garde l’anglais.
- Les formules sont écrites en clair, dans des blocs à chasse fixe :

```
SEM = SD / √n
```

- Les encadrés verts donnent un conseil ; les encadrés orange signalent un piège ou une
  limite.

> **Conseil** : la fenêtre Démarrer propose des données d'exemple pour chaque type de
> table (« Exemple »). Les exemples travaillés du
> tutoriel les utilisent : vous pouvez refaire chaque calcul et comparer vos résultats.

## Sommaire

### Guide de l'utilisateur

1. **Premiers pas** : la fenêtre Démarrer, une première table, un premier graphe, une
   première analyse, enregistrer un projet.
2. **L'interface** : menus, ruban, navigateur, Inspecteur, barre d'état, raccourcis,
   préférences.
3. **Les tables de données** : les huit types de tables, les formats de saisie, la saisie
   comme dans un tableur, le format des tables.
4. **Les graphes** : créer un graphe, changer son type, le modifier à la souris, les fenêtres
   Formater le graphe et Formater les axes, légendes, annotations, couleurs.
5. **Layouts, résultats et feuilles de notes** : mise en page, feuilles de résultats, feuilles de notes, feuilles liées.
6. **Importer, exporter, imprimer** : import de fichiers, export des graphes et des tables,
   copier, Word et PowerPoint, impression, scripts.
7. **Vous venez de GraphPad Prism ?** Transférer ses données, retrouver ses commandes et vérifier une analyse recréée.

### Tutoriel de statistiques

1. **Principes de statistique** : description des données, distributions, intervalles de
   confiance, tests d'hypothèse et P, comparaisons multiples, hypothèses des tests.
2. **Choisir une analyse** : quel test pour quelle question.
3. **Transformer et préparer les données** : transformations, normalisation, valeurs
   aberrantes.
4. **Décrire et explorer** : statistiques descriptives, tests de normalité, distributions
   de fréquences, aire sous la courbe.
5. **Comparer des groupes** : tests t et non paramétriques, équivalence et
   non-infériorité, ANOVA à un, deux et trois facteurs, analyse de covariance (ANCOVA),
   comparaisons multiples, données emboîtées.
6. **Tables de contingence** : khi-deux, test exact de Fisher (2×2 et r × c), risque relatif, odds ratio, test de McNemar, Q de Cochran, Cochran-Mantel-Haenszel et Breslow-Day.
7. **Corrélation et régression** : corrélation (Pearson, Spearman, tau-b de Kendall),
   corrélation partielle, régression linéaire simple, de Deming, multiple et logistique.
8. **Ajustement de courbes** : régression non linéaire, modèles, comparaison de modèles et
   de jeux de données, courbes d'étalonnage.
9. **Survie** : Kaplan-Meier, comparaison des courbes, modèle de Cox.
10. **Comparaison de méthodes et courbes ROC** : Bland-Altman, concordance de Lin, régression de Passing-Bablok, courbes ROC, comparaison de courbes ROC (DeLong).
11. **Analyses multivariées** : analyse en composantes principales, classification
    hiérarchique, k-means.
12. **Simulation** : simuler des données, Monte Carlo, puissance.
13. **Accord entre évaluateurs et fiabilité** : kappa de Cohen, kappa de Fleiss, corrélation intraclasse (ICC), alpha de Cronbach et oméga de McDonald.

## Citer Variance

Citez la version utilisée (**Aide › Citer Variance**) et, dans les méthodes, le nom
des tests employés, leurs options (bilatéral ou unilatéral, correction de Welch, méthode de
comparaisons multiples…) et le seuil de signification choisi.

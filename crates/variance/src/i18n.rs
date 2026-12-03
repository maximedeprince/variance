//! Bilingual English / French UI localization.
//!
//! The active language is synchronized each frame from [`variance_engine::core::prefs::Language`]
//! combined with OS locale detection (`system_language_is_french()`). Switching language takes
//! effect live on the next frame with zero restart required.

use std::borrow::Cow;
use std::cell::Cell;
use variance_engine::core::SheetKind;
use variance_engine::core::prefs::Language;

thread_local! {
    /// Whether the desktop UI currently renders in French (`false` = English).
    ///
    /// Thread-local so the single UI thread reads it with zero contention and parallel unit/UI
    /// tests never race on the active language.
    static FRENCH: Cell<bool> = const { Cell::new(false) };
}

/// Updates the active UI language flag for the current thread.
pub fn set_french(french: bool) {
    FRENCH.with(|flag| flag.set(french));
}

/// Returns `true` when the desktop UI currently displays French on this thread.
#[must_use]
pub fn is_french() -> bool {
    FRENCH.with(Cell::get)
}

/// Synchronizes the active UI language from user preferences and host OS locale.
pub fn sync(language: Language) {
    let sys = variance_engine::system::system_language_is_french();
    let fr = match language {
        Language::System => sys,
        Language::English => false,
        Language::French => true,
    };
    set_french(fr);
}

/// Translates a static or borrowed UI string into the active language, falling back to `en`.
#[must_use]
pub fn tr(en: &str) -> Cow<'_, str> {
    if !is_french() {
        return Cow::Borrowed(en);
    }
    if let Some(fr) = lookup_fr(en) {
        return Cow::Borrowed(fr);
    }
    if let Some(rest) = en.strip_prefix("Undo ") {
        return Cow::Owned(format!("Annuler {rest}"));
    }
    if let Some(rest) = en.strip_prefix("Redo ") {
        return Cow::Owned(format!("Rétablir {rest}"));
    }
    if let Some(rest) = en.strip_prefix("Go to ") {
        return Cow::Owned(format!("Aller à {}", tr(rest)));
    }
    if let Some(rest) = en.strip_prefix("Analyze · ") {
        return Cow::Owned(format!("Analyser · {}", tr(rest)));
    }
    if let Some(rest) = en.strip_prefix("For ").and_then(|s| s.strip_suffix(" tables")) {
        return Cow::Owned(format!("Pour tables {}", tr(rest)));
    }
    Cow::Borrowed(en)
}

/// Translates a [`SheetKind`] section name (`Tables`, `Notes`, `Results`, `Graphs`, `Layouts`).
#[must_use]
pub fn section_name(kind: SheetKind) -> &'static str {
    if !is_french() {
        return kind.section();
    }
    match kind {
        SheetKind::Data => "Tables",
        SheetKind::Info => "Notes",
        SheetKind::Results => "Résultats",
        SheetKind::Graph => "Graphes",
        SheetKind::Layout => "Planches",
    }
}

/// Looks up an exact French translation across all UI string tables.
fn lookup_fr(en: &str) -> Option<&'static str> {
    for table in [MENUS_FR, RIBBON_AND_PANELS_FR, DIALOGS_FR, STATS_AND_PLOTS_FR] {
        if let Some((_, fr)) = table.iter().find(|&&(k, _)| k == en) {
            return Some(fr);
        }
    }
    None
}

/// Top-level menus, submenus, menu commands, and context-menu entries.
const MENUS_FR: &[(&str, &str)] = &[
    // Top-level menu bar
    ("File", "Fichier"),
    ("Edit", "Édition"),
    ("View", "Affichage"),
    ("Sheet", "Feuille"),
    ("Analysis", "Analyse"),
    ("Format", "Format"),
    ("Objects", "Objets"),
    ("Tools", "Outils"),
    ("Help", "Aide"),
    // File menu
    ("New Project", "Nouveau projet"),
    ("New Table…", "Nouvelle table…"),
    ("New Table, No Graph…", "Nouvelle table sans graphe…"),
    ("Open…", "Ouvrir…"),
    ("Recent Files", "Fichiers récents"),
    ("Recent", "Récents"),
    ("(none)", "(aucun)"),
    ("Add Sheets from a File…", "Ajouter des feuilles d’un fichier…"),
    ("Save", "Enregistrer"),
    ("Save As…", "Enregistrer sous…"),
    ("Save Other", "Autres enregistrements"),
    ("Copy of the Project…", "Copie du projet…"),
    ("Save a Copy…", "Enregistrer une copie…"),
    ("As a Template…", "Comme modèle…"),
    ("Save as Template…", "Enregistrer comme modèle…"),
    ("As an Example…", "Comme exemple…"),
    ("Linked Sheets as a Project…", "Feuilles liées en projet…"),
    ("Linked Sheets as a Method…", "Feuilles liées en méthode…"),
    ("Rename File…", "Renommer le fichier…"),
    ("Import Data…", "Importer des données…"),
    ("Export", "Exporter"),
    ("Export…", "Exporter…"),
    ("This Sheet…", "Cette feuille…"),
    ("All Graphs…", "Tous les graphes…"),
    ("All Layouts…", "Toutes les planches…"),
    ("To PowerPoint", "Vers PowerPoint"),
    ("To Word", "Vers Word"),
    ("Email", "Courriel"),
    ("Project", "Projet"),
    ("Linked Sheets", "Feuilles liées"),
    ("Current Sheet", "Feuille active"),
    ("Print…", "Imprimer…"),
    ("Print", "Imprimer"),
    ("Print to PDF…", "Imprimer en PDF…"),
    ("Printer…", "Imprimante…"),
    ("Close", "Fermer"),
    ("Close All", "Tout fermer"),
    ("Quit", "Quitter"),
    // Edit menu
    ("Undo", "Annuler"),
    ("Redo", "Rétablir"),
    ("Cut", "Couper"),
    ("Copy", "Copier"),
    ("Paste", "Coller"),
    ("Paste Transposed", "Coller transposé"),
    ("Paste Special…", "Collage spécial…"),
    ("Select", "Sélectionner"),
    ("All", "Tout"),
    ("Select All", "Tout sélectionner"),
    ("Column", "Colonne"),
    ("Row", "Ligne"),
    ("Find…", "Rechercher…"),
    ("Find", "Rechercher"),
    ("Exclude or Include Values", "Exclure ou inclure des valeurs"),
    ("Exclude / Include Value", "Exclure / inclure la valeur"),
    ("Clear", "Effacer"),
    ("Rows and Columns", "Lignes et colonnes"),
    ("Insert Rows or Columns…", "Insérer des lignes ou colonnes…"),
    ("Delete Rows or Columns…", "Supprimer des lignes ou colonnes…"),
    ("Fill with a Series…", "Remplir par une série…"),
    ("Sort by X", "Trier par X"),
    ("Sort by Row Label", "Trier par libellé de ligne"),
    ("Reverse Rows", "Inverser les lignes"),
    ("Column Names…", "Noms des colonnes…"),
    ("Add a Subcolumn", "Ajouter une sous-colonne"),
    ("Remove Data Set", "Supprimer le jeu de données"),
    // View menu
    ("Theme", "Thème"),
    ("Light", "Clair"),
    ("Dark", "Sombre"),
    ("Same as System", "Selon le système"),
    ("Language", "Langue"),
    ("System (auto)", "Système (auto)"),
    ("Zoom", "Zoom"),
    ("Zoom In", "Zoom avant"),
    ("Zoom Out", "Zoom arrière"),
    ("Actual Size (100%)", "Taille réelle (100 %)"),
    ("Fit Page", "Ajuster à la page"),
    ("Single Sheet", "Feuille unique"),
    ("Gallery", "Galerie"),
    ("Split View", "Vue scindée"),
    ("One Sheet", "Une feuille"),
    ("Two Sheets, One Above the Other", "Deux feuilles superposées"),
    ("Two Sheets Side by Side", "Deux feuilles côte à côte"),
    ("Ribbon", "Ruban"),
    ("Navigator", "Navigateur"),
    ("Inspector", "Inspecteur"),
    ("Status Bar", "Barre d’état"),
    ("Rulers", "Règles"),
    ("Grid", "Grille"),
    ("Row Labels", "Libellés de lignes"),
    ("Go To", "Aller à"),
    ("Previous Sheet", "Feuille précédente"),
    ("Next Sheet", "Feuille suivante"),
    ("Results Tab", "Onglet de résultats"),
    ("Show Hidden Warnings Again", "Réafficher les alertes masquées"),
    // Sheet & Family menu
    ("New Notes", "Nouvelles notes"),
    ("New Notes Sheet", "Nouvelle feuille de notes"),
    ("New Analysis…", "Nouvelle analyse…"),
    ("New Graph…", "Nouveau graphe…"),
    ("New Graph", "Nouveau graphe"),
    ("New Graph of These Data", "Nouveau graphe de ces données"),
    ("Graphs for Tables…", "Graphes pour les tables…"),
    ("Create Graphs…", "Créer des graphes…"),
    ("New Layout…", "Nouvelle planche…"),
    ("Duplicate Sheet", "Dupliquer la feuille"),
    ("Rename…", "Renommer…"),
    ("Rename Sheet", "Renommer la feuille"),
    ("Delete…", "Supprimer…"),
    ("Delete Sheets…", "Supprimer des feuilles…"),
    ("Sort Sheets…", "Réorganiser les feuilles…"),
    ("Lock Sheet", "Verrouiller la feuille"),
    ("Lock / Unlock Sheet", "Verrouiller / déverrouiller la feuille"),
    ("Color Tag", "Étiquette de couleur"),
    ("Color Tag for All", "Étiquette pour toute la famille"),
    ("Links Between Sheets…", "Liens entre feuilles…"),
    ("Gallery of Linked Sheets", "Galerie des feuilles liées"),
    ("Duplicate Linked Sheets…", "Dupliquer les feuilles liées…"),
    ("Copy Linked Sheets with an Empty Table…", "Copier les feuilles liées avec une table vide…"),
    (
        "Reuse the Analyses and Graphs of Another Table…",
        "Réutiliser les analyses et graphes d’une autre table…",
    ),
    ("Save as a Project…", "Enregistrer en projet…"),
    ("Save as a Method…", "Enregistrer en méthode…"),
    ("Delete Linked Sheets…", "Supprimer les feuilles liées…"),
    ("Open Linked Sheet", "Ouvrir une feuille liée"),
    ("Expand All", "Tout déplier"),
    ("Collapse All", "Tout replier"),
    ("Group Results with Their Table", "Regrouper les résultats avec leur table"),
    // Analysis & Format menus
    ("Choose an Analysis…", "Choisir une analyse…"),
    ("Analyze…", "Analyser…"),
    ("Analyze", "Analyser"),
    ("Analysis Settings…", "Paramètres d’analyse…"),
    ("Recalculate All", "Tout recalculer"),
    ("Run Simulation Again", "Relancer la simulation"),
    ("Custom Equations…", "Équations personnalisées…"),
    ("Table Type and Format…", "Type et format de table…"),
    ("Format Table…", "Formater la table…"),
    ("Number Format…", "Format des nombres…"),
    ("Column Width…", "Largeur des colonnes…"),
    ("Point Style…", "Style des points…"),
    ("Cell Color", "Couleur de cellule"),
    ("Larger Text", "Agrandir le texte"),
    ("Smaller Text", "Réduire le texte"),
    ("Analyzed Data…", "Données analysées…"),
    ("Decimal Places…", "Décimales…"),
    ("Graph Grid…", "Grille des graphes…"),
    ("Page Size…", "Format de page…"),
    ("Portrait / Landscape", "Portrait / Paysage"),
    ("Background Color…", "Couleur de fond…"),
    ("Plot Area Color…", "Couleur de la zone de tracé…"),
    ("Attach to a Table…", "Rattacher à une table…"),
    ("Text Font…", "Police du texte…"),
    ("Text Format…", "Format du texte…"),
    ("Selected Text", "Texte sélectionné"),
    ("Bold", "Gras"),
    ("Italic", "Italique"),
    ("Underline", "Souligné"),
    ("Superscript", "Exposant"),
    ("Subscript", "Indice"),
    ("Fixed-Width Font", "Police à chasse fixe"),
    ("Import Text…", "Importer du texte…"),
    ("Graph Type…", "Type de graphe…"),
    ("Graph Type", "Type de graphe"),
    ("Plotted Data Sets…", "Jeux de données tracés…"),
    ("Data Set Style…", "Style des jeux de données…"),
    ("Axes", "Axes"),
    ("Frame and Crossing…", "Cadre et croisement…"),
    ("X Axis…", "Axe X…"),
    ("Y Axis…", "Axe Y…"),
    ("Second Y Axis…", "Second axe Y…"),
    ("Axis Titles…", "Titres des axes…"),
    ("Palette", "Palette"),
    ("My Palettes", "Mes palettes"),
    ("Next Palette", "Palette suivante"),
    ("Previous Palette", "Palette précédente"),
    ("Edit Palettes…", "Modifier les palettes…"),
    ("Match Graphs to an Example…", "Harmoniser sur un graphe modèle…"),
    ("Order and Orientation", "Ordre et orientation"),
    ("Reverse Data Sets", "Inverser les jeux de données"),
    ("Reverse Legend", "Inverser la légende"),
    ("Swap Rows and Columns", "Permuter lignes et colonnes"),
    ("Horizontal / Vertical Bars", "Barres horizontales / verticales"),
    ("Value Labels on Bars", "Valeurs sur les barres"),
    ("Y = X Line", "Droite Y = X"),
    ("Graph Size", "Taille du graphe"),
    ("Smaller", "Plus petit"),
    ("Larger", "Plus grand"),
    ("Exact Size…", "Taille exacte…"),
    // Objects menu
    ("Insert", "Insérer"),
    ("Text", "Texte"),
    ("Text Box", "Zone de texte"),
    ("Line", "Ligne"),
    ("Arrow", "Flèche"),
    ("Labeled Line", "Ligne annotée"),
    ("Rectangle", "Rectangle"),
    ("Ellipse", "Ellipse"),
    ("Arc", "Arc"),
    ("Equation (LaTeX text)", "Équation (texte LaTeX)"),
    ("Picture…", "Image…"),
    ("Embedded Table…", "Table incorporée…"),
    ("Value from Notes or Results…", "Valeur de notes ou résultats…"),
    ("Add a Graph…", "Ajouter un graphe…"),
    ("Special Character", "Caractère spécial"),
    ("Significance Brackets…", "Barres de significativité…"),
    ("Compact Letter Display…", "Lettres de groupes…"),
    ("Number-at-Risk Table", "Tableau des sujets à risque"),
    ("Sticky Note", "Note autocollante"),
    ("Attachments and Voice Memos…", "Pièces jointes et mémos vocaux…"),
    ("Align", "Aligner"),
    ("Distribute", "Répartir"),
    ("Horizontally", "Horizontalement"),
    ("Vertically", "Verticalement"),
    ("Line Up X Axes", "Aligner les axes X"),
    ("Line Up Y Axes", "Aligner les axes Y"),
    ("Center on the Page", "Centrer sur la page"),
    ("Same Size for All Graphs", "Même taille pour tous les graphes"),
    ("Bring to Front", "Mettre au premier plan"),
    ("Send to Back", "Mettre à l’arrière-plan"),
    ("Group", "Grouper"),
    ("Ungroup", "Dégrouper"),
    ("Lock / Unlock", "Verrouiller / déverrouiller"),
    ("Duplicate", "Dupliquer"),
    ("Delete", "Supprimer"),
    ("Position and Size…", "Position et taille…"),
    ("Move by One Step", "Déplacer d’un pas"),
    ("Left", "Gauche"),
    ("Right", "Droite"),
    ("Up", "Haut"),
    ("Down", "Bas"),
    // Tools & Help menus
    ("Command Palette…", "Palette de commandes…"),
    ("Calculators…", "Calculateurs…"),
    ("Scripts", "Scripts"),
    ("Script Editor…", "Éditeur de scripts…"),
    ("Run a Script File…", "Exécuter un fichier script…"),
    ("Check the XML Export…", "Vérifier l’export XML…"),
    ("Associate .var Files", "Associer les fichiers .var"),
    ("Preferences…", "Préférences…"),
    ("User Guide", "Guide d’utilisation"),
    ("Statistics Tutorial", "Tutoriel de statistiques"),
    ("Fitting Curves", "Ajustement de courbes"),
    ("Tips", "Astuces"),
    ("Keyboard Shortcuts", "Raccourcis clavier"),
    ("Open the Demo Project", "Ouvrir le projet de démonstration"),
    ("Open the Demonstration Project", "Ouvrir le projet de démonstration"),
    ("Citing Variance", "Citer Variance"),
    ("Check for Updates…", "Vérifier les mises à jour…"),
    ("About Variance", "À propos de Variance"),
    ("Select a sheet", "Sélectionner une feuille"),
];

/// Ribbon groups, tooltips, navigator, inspector, and sheet headers.
const RIBBON_AND_PANELS_FR: &[(&str, &str)] = &[
    // Ribbon group captions
    ("Sheets", "Feuilles"),
    ("Analyses", "Analyses"),
    ("Annotate", "Annoter"),
    ("Font", "Police"),
    ("Output", "Sortie"),
    // Ribbon & corner tooltips
    (
        "Import data from a text file or a spreadsheet",
        "Importer des données depuis un fichier texte ou un tableur",
    ),
    (
        "New project, data table or demonstration project",
        "Nouveau projet, table de données ou projet de démonstration",
    ),
    ("Open a project, or one of the recent files", "Ouvrir un projet ou un fichier récent"),
    ("Save the project (Ctrl+S)", "Enregistrer le projet (Ctrl+S)"),
    ("Save as, save a copy or a template", "Enregistrer sous, en copie ou comme modèle"),
    (
        "New table, graph, layout, notes or sticky note",
        "Nouvelle table, graphe, planche, notes ou post-it",
    ),
    ("Duplicate the sheet or its linked sheets", "Dupliquer la feuille ou ses feuilles liées"),
    ("Delete the selected sheet(s)", "Supprimer la ou les feuilles sélectionnées"),
    ("Color tag of the sheet in the navigator", "Étiquette de couleur dans le navigateur"),
    (
        "Lock the sheet: no recalculation, no editing",
        "Verrouiller la feuille : ni recalcul ni modification",
    ),
    ("Attachments and voice memos of the sheet", "Pièces jointes et mémos vocaux de la feuille"),
    ("Cut (Ctrl+X)", "Couper (Ctrl+X)"),
    ("Copy (Ctrl+C)", "Copier (Ctrl+C)"),
    ("Paste (Ctrl+V)", "Coller (Ctrl+V)"),
    ("Paste transposed or with options", "Coller transposé ou avec options"),
    ("Nonlinear regression (curve fitting)", "Régression non linéaire (ajustement de courbes)"),
    ("Simple linear regression", "Régression linéaire simple"),
    ("t test: compare two groups", "Test t : comparer deux groupes"),
    (
        "One-way ANOVA: compare three or more groups",
        "ANOVA à un facteur : comparer trois groupes ou plus",
    ),
    ("Survival curves (Kaplan-Meier)", "Courbes de survie (Kaplan-Meier)"),
    ("Descriptive statistics", "Statistiques descriptives"),
    (
        "Choose an analysis of these data: regressions, comparisons, survival, transforms…",
        "Choisir une analyse : régressions, comparaisons, survie, transformations…",
    ),
    (
        "Edit the settings of this analysis (Ctrl+Shift+A)",
        "Modifier les paramètres de cette analyse (Ctrl+Maj+A)",
    ),
    ("Recalculate every analysis", "Recalculer toutes les analyses"),
    ("Run the simulation again (Shift+F9)", "Relancer la simulation (Maj+F9)"),
    ("Change the type of graph", "Changer le type de graphe"),
    (
        "Format the graph: data sets, axes, colors",
        "Formater le graphe : jeux de données, axes, couleurs",
    ),
    ("Palette of the graph", "Palette du graphe"),
    ("Match graphs to an example graph", "Harmoniser plusieurs graphes sur un exemple"),
    ("Sort or reverse the rows", "Trier ou inverser les lignes"),
    (
        "Exclude or include the selected values (Ctrl+Shift+D)",
        "Exclure ou inclure les valeurs sélectionnées (Ctrl+Maj+D)",
    ),
    ("Number of decimals and number format", "Nombre de décimales et format des nombres"),
    (
        "Format points: color, symbol and size of the selected values in every graph",
        "Formater les points : couleur, symbole et taille dans tous les graphes",
    ),
    (
        "Export the sheet: graphs as PDF, SVG, EPS, EMF, PNG, TIFF…, tables as CSV or XML (Ctrl+Shift+E)",
        "Exporter la feuille : graphes en PDF, SVG, EPS, PNG, TIFF…, tables en CSV ou XML (Ctrl+Maj+E)",
    ),
    ("Print the sheet (Ctrl+P)", "Imprimer la feuille (Ctrl+P)"),
    ("Printer and page setup", "Imprimante et mise en page"),
    (
        "Guide: user guide and statistics tutorial (F1)",
        "Guide d’utilisation et tutoriel de statistiques (F1)",
    ),
    ("Switch to the light theme", "Passer au thème clair"),
    ("Switch to the dark theme", "Passer au thème sombre"),
    (
        "Show or hide the Inspector (properties of the selection)",
        "Afficher ou masquer l’Inspecteur",
    ),
    ("Gallery of the sheets of this section", "Galerie des feuilles de cette section"),
    // Sheet toolbar buttons & Inspector
    ("Settings…", "Paramètres…"),
    ("Copy Methods", "Copier Méthodes"),
    ("Check in R…", "Vérifier dans R…"),
    ("Check in Python…", "Vérifier dans Python…"),
    ("Plot These Results", "Tracer ces résultats"),
    ("Analyze These Results", "Analyser ces résultats"),
    ("Graph", "Graphe"),
    ("No sheet selected.", "Aucune feuille sélectionnée."),
    ("Table type", "Type de table"),
    ("X values", "Valeurs X"),
    ("Y values", "Valeurs Y"),
    ("Replicates", "Réplicats"),
    ("Subcolumns", "Sous-colonnes"),
    ("Rows", "Lignes"),
    ("X title", "Titre X"),
    ("Data sets", "Jeux de données"),
    ("+ Add data set", "+ Ajouter un jeu"),
    ("Save as Default", "Définir par défaut"),
    ("Page", "Page"),
    ("Landscape", "Paysage"),
    ("Journal preset", "Format revue"),
    ("Journal preset:", "Format revue :"),
    ("Apply preset…", "Appliquer un format…"),
    ("Background", "Arrière-plan"),
    ("Graphs on the page", "Graphes sur la page"),
    ("Add placeholder", "Ajouter un emplacement"),
    ("Same size", "Même taille"),
    ("Arrange graphs…", "Disposer les graphes…"),
    ("Notes sheet", "Feuille de notes"),
    ("Linked to:", "Liée à :"),
    ("Whole project", "Tout le projet"),
    ("Outputs:", "Sorties :"),
    ("Output tables", "Tables de sortie"),
    ("Ready", "Prêt"),
    ("Filter sheets…", "Filtrer les feuilles…"),
    ("Add a table…", "Ajouter une table…"),
    ("Add notes…", "Ajouter des notes…"),
    ("Add a graph…", "Ajouter un graphe…"),
    ("Add a layout…", "Ajouter une planche…"),
];

/// Dialog titles, buttons, Preferences, Start window, Command Palette, Updates, Check in R / Python.
const DIALOGS_FR: &[(&str, &str)] = &[
    // Common dialog buttons
    ("OK", "OK"),
    ("Cancel", "Annuler"),
    ("Done", "Terminer"),
    ("Apply", "Appliquer"),
    ("Defaults", "Par défaut"),
    ("Restore defaults", "Rétablir par défaut"),
    ("Create", "Créer"),
    ("Yes", "Oui"),
    ("No", "Non"),
    ("Discard", "Ignorer"),
    ("Retry", "Réessayer"),
    // Dialog window titles
    ("Start", "Démarrer"),
    ("New table", "Nouvelle table"),
    ("Preferences", "Préférences"),
    ("Choose an Analysis", "Choisir une analyse"),
    ("Format Graph", "Formater le graphe"),
    ("Format Axes", "Formater les axes"),
    ("Format Object", "Formater l’objet"),
    ("Table Type and Format", "Type et format de table"),
    ("Page Size", "Format de page"),
    ("Arrange Graphs on a Layout", "Disposer les graphes sur une planche"),
    ("Add a Graph to the Layout", "Ajouter un graphe à la planche"),
    ("Assign Graph to Placeholder", "Affecter un graphe à l’emplacement"),
    ("Position Object", "Positionner l’objet"),
    ("Embedded Table", "Table incorporée"),
    ("Insert a Value from Notes or Results", "Insérer une valeur de notes ou résultats"),
    ("Command Palette", "Palette de commandes"),
    ("Check for Updates", "Vérifier les mises à jour"),
    ("Check in R", "Vérifier dans R"),
    ("Check in Python", "Vérifier dans Python"),
    ("Reorder Sheets", "Réorganiser les feuilles"),
    ("Unsaved changes", "Modifications non enregistrées"),
    ("Prism import", "Import Prism"),
    ("Import Data", "Importer des données"),
    ("Export Table", "Exporter la table"),
    ("Script Editor", "Éditeur de scripts"),
    ("Statistical Calculators", "Calculateurs statistiques"),
    ("Custom Equations", "Équations personnalisées"),
    ("Match Graphs to an Example", "Harmoniser sur un graphe modèle"),
    ("Define Color Scheme", "Modifier les palettes"),
    ("Change Graph Type", "Changer le type de graphe"),
    ("Create New Graph", "Créer un nouveau graphe"),
    ("Create Graphs", "Créer des graphes"),
    ("Select Sheets to Import", "Choisir les feuilles à importer"),
    // Start window
    ("Demo project", "Projet démo"),
    ("Guide", "Guide"),
    ("Tutorial", "Tutoriel"),
    ("Also create a graph", "Créer aussi un graphe"),
    ("Start with sample data", "Démarrer avec des données d’exemple"),
    ("Enter empty table", "Table vide"),
    ("Data sets:", "Jeux de données :"),
    ("compare groups", "comparer des groupes"),
    ("groups across two factors", "groupes selon deux facteurs"),
    ("units measured several times", "unités mesurées plusieurs fois"),
    ("curves and regression", "courbes et régression"),
    ("time until an event", "délai avant un événement"),
    ("counts in categories", "effectifs par catégorie"),
    ("shares of a total", "parts d’un total"),
    ("many variables per subject", "plusieurs variables par sujet"),
    ("Settings", "Paramètres"),
    ("Preview", "Aperçu"),
    ("Start with", "Démarrer avec"),
    ("Empty table", "Table vide"),
    ("Example", "Exemple"),
    ("Also draw its graph", "Tracer aussi son graphe"),
    ("Series", "Séries"),
    ("Variables", "Variables"),
    ("Entered as", "Saisi comme"),
    ("Times", "Temps"),
    ("Unit", "Unité"),
    ("Values", "Valeurs"),
    ("Units / group", "Unités / groupe"),
    ("Nothing to set: the table starts empty.", "Rien à régler : la table démarre vide."),
    ("One value per point", "Une valeur par point"),
    ("Replicates side by side", "Réplicats côte à côte"),
    ("Center and error, computed elsewhere", "Centre et erreur calculés ailleurs"),
    ("Independent groups, values in columns", "Groupes indépendants, valeurs en colonnes"),
    ("Matched values, one subject per row", "Valeurs appariées, un sujet par ligne"),
    ("Numbers", "Nombres"),
    ("Numbers ± error (horizontal bars)", "Nombres ± erreur (barres horizontales)"),
    ("Dates", "Dates"),
    ("Elapsed times", "Temps écoulés"),
    ("Start and end dates", "Dates de début et de fin"),
    ("days", "jours"),
    ("weeks", "semaines"),
    ("months", "mois"),
    ("years", "ans"),
    (
        "Each subject is a row: its time, then 1 if the event happened or 0 if it was censored, in the column of its group.",
        "Chaque sujet est une ligne : son temps, puis 1 si l’événement survient ou 0 s’il est censuré, dans la colonne de son groupe.",
    ),
    (
        "One subcolumn per experimental unit (an animal, a culture…); its rows hold the repeated measurements of that unit.",
        "Une sous-colonne par unité expérimentale (animal, culture…) ; ses lignes contiennent les mesures répétées de cette unité.",
    ),
    // Navigator & Status bar
    ("Search…", "Rechercher…"),
    ("Tables and Results", "Tables et Résultats"),
    ("Drop file to open or import", "Déposez un fichier pour l’ouvrir ou l’importer"),
    ("Choose a sheet", "Choisir une feuille"),
    ("Back to a single sheet", "Revenir à une seule feuille"),
    ("Previous sheet (Ctrl+PgUp)", "Feuille précédente (Ctrl+PgUp)"),
    ("Next sheet (Ctrl+PgDn)", "Feuille suivante (Ctrl+PgDn)"),
    (
        "Go to a linked sheet (its data, analyses, graphs, layouts)",
        "Aller à une feuille liée (données, analyses, graphes, planches)",
    ),
    ("Zoom in (Ctrl+=)", "Zoom avant (Ctrl+=)"),
    ("Zoom out (Ctrl+-)", "Zoom arrière (Ctrl+-)"),
    ("LINKED", "LIÉE"),
    ("LOCKED", "VERROUILLÉE"),
    ("ORPHANED", "ORPHELINE"),
    // Command Palette & Updates
    (
        "Type a command, sheet name, or statistical analysis…",
        "Tapez une commande, une feuille ou une analyse statistique…",
    ),
    ("No matching command or sheet.", "Aucune commande ni feuille correspondante."),
    (
        "↑↓ Navigate   ·   Enter Run   ·   Esc Close",
        "↑↓ Naviguer   ·   Entrée Exécuter   ·   Échap Fermer",
    ),
    ("Copy Methods Paragraph", "Copier le paragraphe Méthodes"),
    ("Format Graph…", "Formater le graphe…"),
    ("Format Axes & Journal Presets…", "Formater les axes et formats revue…"),
    ("Change Graph Type…", "Changer le type de graphe…"),
    ("Export Results Table…", "Exporter la table de résultats…"),
    ("Arrange Graphs on Layout…", "Disposer les graphes sur la planche…"),
    ("Page Size & Journal Presets…", "Format de page et formats revue…"),
    ("Add a Graph to Layout…", "Ajouter un graphe à la planche…"),
    ("Layout", "Planche"),
    ("Table", "Table"),
    ("Analyze Data…", "Analyser les données…"),
    ("Open Project or Prism File…", "Ouvrir un projet ou fichier Prism…"),
    ("Import Data (CSV / Excel)…", "Importer des données (CSV / Excel)…"),
    ("Save Project", "Enregistrer le projet"),
    ("Save Project As…", "Enregistrer le projet sous…"),
    ("Export Current Sheet…", "Exporter la feuille active…"),
    ("Find in Project…", "Rechercher dans le projet…"),
    ("Recalculate All Analyses", "Recalculer toutes les analyses"),
    ("Statistical Calculators…", "Calculateurs statistiques…"),
    ("Switch to Light Theme", "Passer au thème clair"),
    ("Switch to Dark Theme", "Passer au thème sombre"),
    ("Switch Language to French", "Passer l’interface en français"),
    ("Switch Language to English", "Switch Language to English"),
    ("Toggle Inspector Panel", "Afficher / masquer l’Inspecteur"),
    ("Toggle Gallery View", "Afficher / masquer la Galerie"),
    ("Open Demo Project", "Ouvrir le projet de démonstration"),
    ("Checking GitHub Releases…", "Vérification des versions sur GitHub…"),
    ("Open Release Page", "Ouvrir la page de téléchargement"),
    ("View all releases on GitHub", "Voir toutes les versions sur GitHub"),
    // Check in R & Python buttons
    ("Run in R now", "Exécuter dans R"),
    ("Run in R again", "Relancer dans R"),
    ("Running in R…", "Exécution dans R…"),
    ("Open in R / RStudio", "Ouvrir dans R / RStudio"),
    ("Run in Python now", "Exécuter dans Python"),
    ("Run in Python again", "Relancer dans Python"),
    ("Running in Python…", "Exécution dans Python…"),
    ("Open .py script", "Ouvrir le script .py"),
    ("Save script & data…", "Enregistrer script et données…"),
    ("Copy script", "Copier le script"),
    ("Copy table", "Copier le tableau"),
    ("Copy output", "Copier la sortie"),
    ("Script language", "Langue du script"),
    // Preferences sections
    ("Saving and Printing", "Enregistrement et impression"),
    ("Graph Defaults", "Graphes par défaut"),
    ("Notes Sheet", "Feuille de notes"),
    ("Folders", "Dossiers"),
    ("Services", "Services"),
    ("Units", "Unités"),
    ("Centimeters", "Centimètres"),
    ("Inches", "Pouces"),
    ("Read 1-2-2030 as", "Lire 1-2-2030 comme"),
    ("1 February", "1 février"),
    ("2 January", "2 janvier"),
    ("Table font size", "Taille de police des tables"),
    (
        "Use a true minus sign (−) instead of a hyphen in graphs",
        "Utiliser un vrai signe moins (−) plutôt qu’un trait d’union",
    ),
    ("Show tooltips", "Afficher les info-bulles"),
    ("Autocomplete titles", "Complétion automatique des titres"),
    (
        "Show data tables together with their results in the navigator",
        "Afficher les tables avec leurs résultats dans le navigateur",
    ),
    (
        "Automatic backup every (minutes, 0 = never)",
        "Sauvegarde automatique toutes les (minutes, 0 = jamais)",
    ),
    ("Also back up when going to another sheet", "Sauvegarder aussi en changeant de feuille"),
    ("Offer to recover unsaved work at startup", "Proposer la récupération au démarrage"),
    ("Decimal separator (copy and export)", "Séparateur décimal (copie et export)"),
    ("System (,)", "Système (,)"),
    ("System (.)", "Système (.)"),
    ("Point (.)", "Point (.)"),
    ("Comma (,)", "Virgule (,)"),
    ("Default palette", "Palette par défaut"),
    ("Plot area (pt)", "Zone de tracé (pt)"),
    ("Error bars", "Barres d’erreur"),
    ("Scatter plots", "Nuages de points"),
    ("Symbol size", "Taille des symboles"),
    ("Line width", "Épaisseur des traits"),
    ("Significant digits", "Chiffres significatifs"),
    ("P value format", "Format des valeurs p"),
    (
        "Create a notes sheet with each new table",
        "Créer une feuille de notes avec chaque nouvelle table",
    ),
    ("Default constants:", "Constantes par défaut :"),
    ("+ Add constant", "+ Ajouter une constante"),
    ("Projects", "Projets"),
    ("Exports", "Exports"),
    ("Templates and examples", "Modèles et exemples"),
    ("Extended diagnostic log", "Journal de diagnostic étendu"),
    ("Open the log folder", "Ouvrir le dossier des journaux"),
    ("Show hidden warnings again", "Réafficher les alertes masquées"),
    // Format Axes / Graph tabs
    ("Frame and Crossing", "Cadre et croisement"),
    ("X Axis", "Axe X"),
    ("Y Axis", "Axe Y"),
    ("Second Y Axis", "Second axe Y"),
    ("Titles and Fonts", "Titres et polices"),
    ("Plot area size", "Taille de la zone de tracé"),
    ("Axes: thickness and color", "Axes : épaisseur et couleur"),
    ("Frame and Grid Lines", "Cadre et quadrillage"),
    ("Origin", "Origine"),
];

/// Table types, graph types, and analysis family names.
const STATS_AND_PLOTS_FR: &[(&str, &str)] = &[
    // Table kinds
    ("One factor", "Un facteur"),
    ("Two factors", "Deux facteurs"),
    ("Nested", "Imbriqué"),
    ("Survival", "Survie"),
    ("Contingency", "Contingence"),
    ("Parts of whole", "Parts du tout"),
    ("Multiple variables", "Variables multiples"),
    // Analysis families
    ("Prepare Data", "Préparer les données"),
    ("Describe and Explore", "Décrire et explorer"),
    ("Curves and Regression", "Courbes et régression"),
    ("Compare Groups", "Comparer des groupes"),
    ("Clusters", "Classification"),
    ("Simulate", "Simuler"),
    // Graph types
    ("Points only", "Points seuls"),
    ("Points and line", "Points et ligne"),
    ("Line only", "Ligne seule"),
    ("Scatter dot plot", "Nuage de points"),
    ("Scatter with bar", "Barres + points"),
    ("Bar graph", "Diagramme en barres"),
    ("Box and whiskers", "Boîte à moustaches"),
    ("Violin plot", "Diagramme en violon"),
    ("Raincloud plot", "Graphe raincloud"),
    ("SuperPlot", "SuperPlot"),
    ("Before-after", "Avant-après"),
    ("Mean and error", "Moyenne et erreur"),
    ("Floating bars", "Barres flottantes"),
    ("Estimation plot", "Graphe d’estimation"),
    ("Box and violin", "Boîte et violon"),
    ("Interleaved bars", "Barres groupées"),
    ("Stacked bars", "Barres empilées"),
    ("Separated bars", "Barres séparées"),
    ("Heat map", "Carte de chaleur"),
    ("Pie chart", "Diagramme circulaire"),
    ("Donut chart", "Anneau"),
    ("Survival curve", "Courbe de survie"),
    ("Forest plot", "Forest plot"),
    ("Bubble plot", "Graphe à bulles"),
    // Results & Sheet kinds
    ("Tables", "Tables"),
    ("Notes", "Notes"),
    ("Results", "Résultats"),
    ("Graphs", "Graphes"),
    ("Layouts", "Planches"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn dictionary_has_no_empty_or_duplicate_entries() {
        let mut seen = HashSet::new();
        let mut dupes = Vec::new();
        for table in [MENUS_FR, RIBBON_AND_PANELS_FR, DIALOGS_FR, STATS_AND_PLOTS_FR] {
            for &(en, fr) in table {
                assert!(!en.is_empty(), "empty EN key");
                assert!(!fr.is_empty(), "empty FR translation for {en:?}");
                if !seen.insert(en) {
                    dupes.push(en);
                }
            }
        }
        assert!(dupes.is_empty(), "duplicate i18n keys: {dupes:?}");
    }

    #[test]
    fn switches_between_english_and_french_cleanly() {
        set_french(false);
        assert_eq!(tr("File"), "File");
        assert_eq!(tr("Command Palette…"), "Command Palette…");
        assert_eq!(section_name(SheetKind::Graph), "Graphs");

        set_french(true);
        assert_eq!(tr("File"), "Fichier");
        assert_eq!(tr("Command Palette…"), "Palette de commandes…");
        assert_eq!(tr("Copy Methods"), "Copier Méthodes");
        assert_eq!(tr("Check in Python…"), "Vérifier dans Python…");
        assert_eq!(tr("Undo Format"), "Annuler Format");
        assert_eq!(section_name(SheetKind::Graph), "Graphes");
        assert_eq!(section_name(SheetKind::Layout), "Planches");

        // Always leave English restored for sibling parallel tests.
        set_french(false);
    }
}

//! Everyday words of the analyses: a search such as "compare 3 groups" or "avant après" finds
//! them without their statistical name.
//!
//! The words of both languages are always searched, without case or accents, whatever the
//! language of the interface.

use crate::i18n::{fold, lookup_fr};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use variance_engine::analysis::{AnalysisDef, find};

/// Everyday words of each analysis, in English then in French, and those of two entries of the
/// Command Palette. The words of its name need no repeating: they are searched as well.
const WORDS: &[(&str, &str, &str)] = &[
    // Prepare Data
    (
        "transform",
        "log logarithm ln square root reciprocal logit convert function formula",
        "log logarithme ln racine carrée inverse logit convertir fonction formule",
    ),
    (
        "transform_conc",
        "log dose dilution zero units molar",
        "log dose dilution zéro unités molaire",
    ),
    (
        "normalize",
        "percent percentage of control scale 0 100 range minimum maximum",
        "pourcentage du témoin échelle 0 100 minimum maximum",
    ),
    ("prune", "reduce average consecutive rows lighten", "réduire moyenner consécutives alléger"),
    (
        "baseline",
        "subtract background blank divide ratio of columns control",
        "soustraire bruit de fond blanc diviser rapport de colonnes témoin",
    ),
    ("transpose", "swap rows columns flip rotate", "échanger lignes colonnes pivoter"),
    ("fraction_total", "percent percentage proportion sum", "pourcentage proportion somme"),
    (
        "outliers",
        "outlier aberrant extreme odd suspicious remove exclude Grubbs ROUT",
        "aberrant extrême bizarre suspecte retirer exclure Grubbs ROUT",
    ),
    (
        "extract",
        "convert wide long columns variables groups",
        "convertir large long colonnes variables groupes",
    ),
    (
        "select_transform",
        "select subset rows new variable formula",
        "filtrer sélectionner sous-ensemble calculer nouvelle variable formule",
    ),
    // Describe and Explore
    (
        "descriptive",
        "describe summarize mean average median SD SEM standard deviation error quartiles \
         min max CI confidence interval geometric CV coefficient of variation spread",
        "décrire résumer moyenne médiane ET ESM écart type erreur standard quartiles min max \
         IC intervalle de confiance géométrique CV coefficient de variation dispersion",
    ),
    ("row_stats", "mean average SD SEM of replicates time point", "moyenne ET ESM des réplicats"),
    (
        "correlation",
        "relate link relationship association two variables Pearson Spearman Kendall r",
        "relier lien relation association deux variables Pearson Spearman Kendall r",
    ),
    (
        "partial_corr",
        "relate link relationship two variables adjusted controlling confounder age sex",
        "relier lien relation deux variables ajustée facteur de confusion âge sexe",
    ),
    (
        "frequency",
        "histogram shape bins counts cumulative",
        "histogramme répartition forme classes effectifs cumulée",
    ),
    (
        "normality",
        "normal Gaussian bell distribution Shapiro Wilk D'Agostino Anderson Darling \
         Kolmogorov Smirnov QQ plot lognormal",
        "normale gaussienne cloche distribution loi Shapiro Wilk D'Agostino Anderson Darling \
         Kolmogorov Smirnov QQ lognormale",
    ),
    (
        "compare_expected",
        "compare proportion percentage theoretical ratio Mendel chi square chi2 binomial \
         goodness of fit categories",
        "comparer proportion pourcentage théorique répartition Mendel khi deux khi2 chi2 \
         binomial ajustement catégories",
    ),
    (
        "smooth",
        "noise slope peaks Savitzky Golay",
        "bruit pente pics lisser dériver Savitzky Golay",
    ),
    (
        "auc",
        "AUC pharmacokinetics PK peaks exposure trapezoid integral glucose tolerance time course",
        "ASC AUC pharmacocinétique PK pics exposition trapèzes intégrale glycémie cinétique",
    ),
    (
        "pca",
        "reduce dimension summarize many variables genes omics explore",
        "réduire dimension résumer beaucoup de nombreuses variables gènes omique explorer",
    ),
    (
        "pstack",
        "list of P adjusted correction false discoveries Benjamini Hochberg Bonferroni Holm q \
         many tests",
        "liste de P ajustées correction fausses découvertes Benjamini Hochberg Bonferroni Holm q \
         nombreux tests",
    ),
    // Curves and Regression
    (
        "nonlin",
        "fit curve model dose response IC50 EC50 IC 50 EC 50 Kd Km Vmax Michaelis Menten binding \
         decay half life exponential sigmoid Hill kinetics enzyme growth",
        "ajuster courbe modèle dose réponse CI50 CE50 CI 50 CE 50 Kd Km Vmax Michaelis Menten \
         liaison décroissance demi vie exponentielle sigmoïde Hill cinétique enzyme croissance",
    ),
    (
        "interpolate",
        "ELISA unknown concentration assay Bradford BCA qPCR calibration 4PL",
        "ELISA inconnue concentration doser dosage gamme étalon Bradford BCA qPCR calibration 4PL",
    ),
    (
        "linear",
        "straight line slope intercept trend predict relate link relationship two variables fit \
         compare slopes",
        "droite pente ordonnée à l'origine tendance prédire relier lien relation deux variables \
         ajuster comparer pentes",
    ),
    (
        "logistic_simple",
        "binary yes no 0 1 probability predict odds ratio",
        "binaire oui non 0 1 probabilité prédire rapport des cotes odds ratio",
    ),
    ("spline", "smooth loess curve without model Akima", "lisser loess courbe sans modèle Akima"),
    (
        "deming",
        "compare two methods instruments devices errors in both X Y agreement",
        "comparer deux méthodes appareils erreurs sur X et Y accord",
    ),
    (
        "passing_bablok",
        "compare two methods instruments devices agreement nonparametric",
        "comparer deux méthodes appareils accord non paramétrique",
    ),
    (
        "multiple_linear",
        "predict explain several predictors several variables adjust count counts events Poisson \
         negative binomial",
        "prédire expliquer plusieurs prédicteurs plusieurs variables ajuster comptages \
         événements Poisson binomiale négative",
    ),
    (
        "multiple_logistic",
        "predict explain several predictors several variables adjust binary yes no risk factors \
         odds ratio",
        "prédire expliquer plusieurs prédicteurs plusieurs variables ajuster binaire oui non \
         facteurs de risque rapport des cotes odds ratio",
    ),
    (
        "cox",
        "survival time event death several variables several predictors adjust risk hazard ratio",
        "survie délai événement décès plusieurs variables plusieurs prédicteurs ajuster risque \
         hazard ratio",
    ),
    ("plot_function", "draw plot equation formula", "tracer dessiner équation formule"),
    // Compare Groups
    (
        "ttest",
        "compare difference effect two groups two treatments two conditions two means t Student \
         Welch Mann Whitney Wilcoxon Kolmogorov Smirnov nonparametric ranks scores paired \
         unpaired before after same subjects matched pairs treated control treatment placebo \
         medians",
        "comparer différence effet deux groupes deux traitements deux conditions deux moyennes t \
         Student Welch Mann Whitney Wilcoxon Kolmogorov Smirnov non paramétrique rangs scores \
         apparié non apparié avant après mêmes sujets paires traité témoin traitement placebo \
         médianes",
    ),
    (
        "one_sample",
        "compare difference one single 1 group theoretical known reference mean median t Student \
         Wilcoxon nonparametric",
        "comparer différence un seul 1 groupe théorique connue référence moyenne médiane t \
         Student Wilcoxon non paramétrique",
    ),
    (
        "equivalence",
        "show equivalent same similar no difference margin TOST bioequivalence generic crossover \
         two groups two treatments",
        "montrer équivalent identique similaire pas de différence marge TOST bioéquivalence \
         générique essai croisé deux groupes deux traitements",
    ),
    (
        "anova1",
        "compare difference effect variance three groups three conditions three doses three \
         treatments three times Tukey Dunnett Bonferroni Holm post hoc Welch Brown Forsythe \
         Kruskal Wallis Friedman Dunn Jonckheere nonparametric ranks scores repeated measures \
         same subjects matched control placebo means medians",
        "comparer différence effet variance trois groupes trois conditions trois doses trois \
         traitements trois temps Tukey Dunnett Bonferroni Holm post hoc Welch Brown Forsythe \
         Kruskal Wallis Friedman Dunn Jonckheere non paramétrique rangs scores mesures répétées \
         mêmes sujets apparié témoin placebo moyennes médianes",
    ),
    (
        "anova2",
        "compare groups effect variance sex treatment time genotype interaction repeated measures \
         same subjects",
        "comparer groupes effet variance sexe traitement temps génotype interaction mesures \
         répétées mêmes sujets",
    ),
    (
        "anova3",
        "compare groups effect variance sex treatment time genotype interaction repeated measures",
        "comparer groupes effet variance sexe traitement temps génotype interaction mesures \
         répétées",
    ),
    (
        "ancova",
        "compare groups adjust baseline initial covariate before after age change",
        "comparer groupes ajuster valeur initiale covariable avant après âge évolution",
    ),
    (
        "multiple_t",
        "compare two groups genes proteins metabolites omics many variables volcano FDR Student \
         Welch Mann Whitney",
        "comparer deux groupes gènes protéines métabolites omique beaucoup de nombreuses \
         variables volcano FDR Student Welch Mann Whitney",
    ),
    (
        "nested_t",
        "compare two groups technical replicates animals cells cultures wells hierarchical \
         pseudoreplication mixed model",
        "comparer deux groupes réplicats techniques animaux cellules cultures puits hiérarchique \
         pseudoréplication modèle mixte",
    ),
    (
        "nested_anova",
        "compare variance three groups technical replicates animals cells cultures wells \
         hierarchical pseudoreplication mixed model",
        "comparer variance trois groupes réplicats techniques animaux cellules cultures puits \
         hiérarchique pseudoréplication modèle mixte",
    ),
    (
        "contingency",
        "compare two groups three groups two proportions percentage rate categories counts yes no \
         binary chi square chi2 Fisher exact 2x2 relative risk odds ratio NNT sensitivity \
         specificity trend Cochran Armitage responders cohort case control",
        "comparer deux groupes trois groupes deux proportions pourcentage taux catégories \
         effectifs oui non binaire khi deux khi2 chi2 Fisher exact 2x2 risque relatif rapport \
         des cotes odds ratio NNT sensibilité spécificité tendance Cochran Armitage répondeurs \
         cohorte cas témoins",
    ),
    (
        "mcnemar",
        "compare percentage yes no binary before after same subjects matched pairs 2x2",
        "comparer pourcentage oui non binaire avant après mêmes sujets paires 2x2",
    ),
    (
        "cochran_q",
        "compare percentage yes no binary three conditions same subjects",
        "comparer pourcentage oui non binaire trois conditions mêmes sujets",
    ),
    (
        "cmh",
        "compare proportion adjust strata center sex age confounder odds ratio",
        "comparer proportion ajuster strates centre sexe âge facteur de confusion rapport des \
         cotes odds ratio",
    ),
    // Agreement and Diagnostics
    (
        "kappa",
        "agreement concordance two observers two readers categories grades diagnosis",
        "accord concordance deux observateurs deux lecteurs deux juges catégories grades \
         diagnostic",
    ),
    (
        "fleiss_kappa",
        "agreement concordance three observers three readers categories grades diagnosis",
        "accord concordance trois observateurs trois lecteurs trois juges catégories grades \
         diagnostic",
    ),
    (
        "icc",
        "agreement reliability repeatability reproducibility raters observers readers ratings \
         scores",
        "accord fiabilité répétabilité reproductibilité évaluateurs observateurs lecteurs juges \
         notes scores",
    ),
    (
        "ccc",
        "agreement compare two methods instruments devices",
        "accord comparer deux méthodes appareils",
    ),
    (
        "cronbach",
        "questionnaire survey scale items questions reliability internal consistency",
        "questionnaire enquête échelle items questions fiabilité cohérence interne",
    ),
    (
        "bland_altman",
        "compare two methods instruments devices bias limits",
        "accord comparer deux méthodes appareils biais limites",
    ),
    (
        "roc",
        "diagnostic threshold cutoff sensitivity specificity AUC marker biomarker patients controls",
        "diagnostique seuil sensibilité spécificité AUC marqueur biomarqueur patients malades \
         témoins",
    ),
    (
        "roc_compare",
        "diagnostic two markers three markers biomarkers AUC",
        "diagnostiques deux marqueurs trois marqueurs biomarqueurs AUC",
    ),
    // Survival
    (
        "survival",
        "log rank logrank time to event death mortality relapse censored follow up compare groups",
        "log rank logrank délai événement décès mort mortalité rechute censuré suivi comparer \
         groupes",
    ),
    // Clusters
    (
        "hclust",
        "group similar subjects dendrogram tree heat map explore many variables genes omics",
        "regrouper sujets semblables groupes dendrogramme arbre carte de chaleur explorer \
         beaucoup de nombreuses variables gènes omique",
    ),
    (
        "kmeans",
        "group similar subjects partition explore many variables",
        "regrouper sujets semblables groupes partition explorer beaucoup de nombreuses variables",
    ),
    // Simulate
    ("sim_xy", "simulate generate noise curve", "simuler générer bruit courbe hasard"),
    (
        "sim_column",
        "simulate generate draw samples normal",
        "simuler générer tirer échantillons hasard",
    ),
    (
        "sim_contingency",
        "simulate generate proportions cohort case control",
        "simuler générer proportions cohorte cas témoins hasard",
    ),
    (
        "monte_carlo",
        "simulate repeat many times power sample size",
        "simuler répéter puissance taille d'échantillon effectif nécessaire",
    ),
    // Entries of the Command Palette
    (
        CALCULATORS,
        "power sample size how many subjects P value t chi square",
        "puissance taille d'échantillon effectif nécessaire combien de sujets valeur P t khi deux",
    ),
    (
        WHICH_TEST,
        "choose chooser help assistant wizard decide right suitable",
        "aide choisir choix assistant décider bon adapté",
    ),
];

/// Everyday words of the entry "Statistical Calculators…" of the Command Palette.
pub const CALCULATORS: &str = "calculators";
/// Everyday words of the entry "Which Test?" of the Command Palette.
const WHICH_TEST: &str = "which_test";

/// Words that say nothing of the analysis looked for: articles, pronouns, and what is said of
/// every analysis.
const EMPTY_WORDS: &str = "\
    a an the of to for in on at by with from and or is are be do does i we my our me you it its \
    this that these those how what which when if than there into between can want need more \
    have has use using analysis analyses analyze analyse statistical statistics test tests data \
    value values run \
    le la les l un une des de du d au aux et ou en par pour sur dans avec entre chez est sont ce \
    cette ces mon ma mes nos notre j ai je on il y que qu qui quoi quel quelle quels quelles \
    comment quand si se s plus faire veux voudrais peut utiliser analyser statistique \
    statistiques donnees valeur valeurs";

/// Beginnings shared by the forms of a same word: "comparison" and "comparer", "apparié" and
/// "appariement".
const STEMS: [&str; 9] =
    ["adjust", "ajust", "appari", "compar", "correl", "differ", "equival", "predi", "simul"];

/// The words of a text, without case or accents.
fn words(text: &str) -> Vec<String> {
    let folded: String = text.chars().map(fold).collect();
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// A word in the form searched: "3" for any number from three on (no analysis makes a
/// difference beyond), the beginning shared by its other forms, or the word itself.
fn canonical(word: &str) -> String {
    let form = match word {
        "two" | "deux" => "2",
        "three" | "four" | "five" | "six" | "several" | "multiple" | "trois" | "quatre"
        | "cinq" | "plusieurs" | "multiples" => "3",
        _ if word.parse().is_ok_and(|n: u32| (3..=20).contains(&n)) => "3",
        _ => STEMS.into_iter().find(|stem| word.starts_with(stem)).unwrap_or(word),
    };
    form.to_string()
}

/// The word that follows a number, with this number: "3 groupes" for "trois", "groupes".
fn counted(pair: &[String]) -> Option<String> {
    match pair {
        [number, word] if ["2", "3"].contains(&number.as_str()) => Some(format!("{number} {word}")),
        _ => None,
    }
}

/// Whether `typed` stands for `known`: its beginning, or its plural or feminine. A word of one
/// or two letters ("t", "3") must be the word itself.
fn stands_for(typed: &str, known: &str) -> bool {
    if typed.chars().count() < 3 {
        return typed == known;
    }
    let singular = typed.strip_suffix(['s', 'x']).unwrap_or(typed);
    let root = if singular.ends_with("ee") { &singular[..singular.len() - 1] } else { singular };
    // A plural is a whole word: "genes" is not the beginning of "generate".
    let inflected = root.len() >= 3 && known.starts_with(root) && known.len() <= root.len() + 2;
    known.starts_with(typed) || inflected
}

/// Words searched, by entry of [`WORDS`]: those of its texts and of its name in both languages,
/// with the numbers and the words they count ("3", "groupes", "3 groupes").
fn index() -> &'static HashMap<&'static str, HashSet<String>> {
    static INDEX: OnceLock<HashMap<&'static str, HashSet<String>>> = OnceLock::new();
    INDEX.get_or_init(|| {
        WORDS
            .iter()
            .map(|&(id, en, fr)| {
                let name = find(id).map_or("", |def| def.name);
                let mut set = HashSet::new();
                for text in [name, lookup_fr(name).unwrap_or_default(), en, fr] {
                    let written = words(text);
                    let forms: Vec<String> = written.iter().map(|w| canonical(w)).collect();
                    set.extend(forms.windows(2).filter_map(counted));
                    set.extend(forms);
                    set.extend(written);
                }
                (id, set)
            })
            .collect()
    })
}

/// Whether an entry knows this word.
fn is_known(word: &str) -> bool {
    index().values().flatten().any(|known| stands_for(word, known))
}

/// A search typed in the list of the analyses or in the Command Palette.
pub struct Search {
    /// The text typed, without case or accents.
    text: String,
    /// The words of the text that an entry must know; empty when the text says too little.
    words: Vec<String>,
}

impl Search {
    /// Reads the text typed.
    pub fn new(typed: &str) -> Self {
        let text: String = typed.trim().chars().map(fold).collect();
        // "More than two groups" is "three groups" (« plus de deux groupes »).
        let mut forms: Vec<String> = words(&text).iter().map(|w| canonical(w)).collect();
        for more in [["more", "than", "2"], ["plus", "de", "2"]] {
            if let Some(at) = forms.windows(3).position(|w| w == more) {
                forms.splice(at..at + 3, ["3".to_string()]);
            }
        }
        forms.retain(|word| !EMPTY_WORDS.split_whitespace().any(|empty| empty == word));

        // "Weight of 3 groups of mice": the words that no entry knows are left out, as long as
        // the others are more numerous. The last word may still be being typed.
        let (mut known, mut known_count, mut unknown_count) = (Vec::new(), 0, 0);
        let mut at = 0;
        while at < forms.len() {
            let pair = forms.get(at..at + 2).and_then(counted).filter(|pair| is_known(pair));
            let taken = 1 + usize::from(pair.is_some());
            let word = pair.unwrap_or_else(|| forms[at].clone());
            at += taken;
            if is_known(&word) {
                known.push(word);
                known_count += taken;
            } else if at < forms.len() || word.chars().count() > 2 {
                unknown_count += 1;
            }
        }
        Self { text, words: if known_count > unknown_count { known } else { Vec::new() } }
    }

    /// Whether the everyday words of the entry `id`, or those of its name, answer the search.
    pub fn describes(&self, id: &str) -> bool {
        !self.words.is_empty()
            && index().get(id).is_some_and(|known| {
                self.words.iter().all(|word| known.iter().any(|k| stands_for(word, k)))
            })
    }

    /// Whether the search describes at least one analysis, or one of the other entries.
    pub fn describes_any(&self) -> bool {
        WORDS.iter().any(|&(id, ..)| self.describes(id))
    }

    /// Whether the search keeps this analysis in a list: nothing typed yet, a part of its name,
    /// or its everyday words.
    pub fn keeps(&self, def: &AnalysisDef) -> bool {
        let named =
            |name: &str| name.chars().map(fold).collect::<String>().contains(self.text.as_str());
        named(def.name) || lookup_fr(def.name).is_some_and(named) || self.describes(def.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_engine::analysis::registry;

    /// The entries whose everyday words answer a search.
    fn found(typed: &str) -> Vec<&'static str> {
        let search = Search::new(typed);
        WORDS.iter().map(|&(id, ..)| id).filter(|id| search.describes(id)).collect()
    }

    #[test]
    fn every_analysis_has_everyday_words_in_both_languages() {
        let mut known: Vec<&str> = WORDS.iter().map(|&(id, ..)| id).collect();
        assert!(known.iter().all(|id| known.iter().filter(|other| *other == id).count() == 1));
        known.retain(|id| ![CALCULATORS, WHICH_TEST].contains(id));
        let mut analyses: Vec<&str> = registry().iter().map(|def| def.id).collect();
        known.sort_unstable();
        analyses.sort_unstable();
        assert_eq!(known, analyses);
        for (id, en, fr) in WORDS {
            assert!(!words(en).is_empty() && !words(fr).is_empty(), "{id}");
        }
    }

    #[test]
    fn everyday_words_find_the_analyses() {
        // Text typed, analyses that must be found, one that must not.
        let searches: &[(&str, &[&str], &str)] = &[
            ("comparer 3 groupes", &["anova1", "nested_anova", "contingency"], "ttest"),
            ("compare three groups", &["anova1", "nested_anova", "contingency"], "ttest"),
            ("compare 3 groups", &["anova1", "nested_anova", "contingency"], "ttest"),
            ("plus de deux groupes", &["anova1"], "ttest"),
            ("more than two groups", &["anova1"], "ttest"),
            ("4 groupes", &["anova1"], "ttest"),
            ("comparer deux groupes", &["ttest", "nested_t", "contingency"], "anova2"),
            ("avant après", &["ttest", "mcnemar", "ancova"], "anova1"),
            ("AVANT/APRES", &["ttest", "mcnemar", "ancova"], "anova1"),
            ("before after", &["ttest", "mcnemar", "ancova"], "anova1"),
            ("mesures répétées", &["anova1", "anova2", "anova3"], "ttest"),
            ("deux facteurs", &["anova2"], "anova1"),
            ("proportions appariées", &["mcnemar"], "contingency"),
            ("khi deux", &["contingency", "compare_expected"], "ttest"),
            ("khi²", &["contingency", "compare_expected"], "ttest"),
            ("chi square", &["contingency", "compare_expected"], "ttest"),
            ("test t", &["ttest", "one_sample", "nested_t"], "anova1"),
            ("Mann-Whitney", &["ttest"], "one_sample"),
            ("log-rank", &["survival"], "cox"),
            ("décès", &["survival", "cox"], "ttest"),
            ("IC50", &["nonlin"], "linear"),
            ("dose réponse", &["nonlin"], "linear"),
            ("histogramme", &["frequency"], "descriptive"),
            ("valeurs aberrantes", &["outliers"], "normality"),
            ("comparer deux méthodes", &["bland_altman", "ccc", "deming"], "ttest"),
            ("gènes", &["multiple_t", "hclust"], "sim_xy"),
            ("effet d'un traitement sur le poids", &["ttest", "anova1"], "nonlin"),
            ("comparer le poids de 3 groupes de souris", &["anova1"], "ttest"),
            ("quel test pour comparer 3 groupes", &["anova1"], "ttest"),
            ("taille d'échantillon", &["monte_carlo", CALCULATORS], "one_sample"),
            ("aide au choix", &[WHICH_TEST], "ttest"),
        ];
        for (typed, expected, wrong) in searches {
            let found = found(typed);
            for id in *expected {
                assert!(found.contains(id), "“{typed}” does not find {id}, but {found:?}");
            }
            assert!(!found.contains(wrong), "“{typed}” finds {wrong}");
        }
    }

    #[test]
    fn a_search_answers_while_it_is_typed() {
        let text = "comparer 3 groupes";
        for end in 3..=text.len() {
            assert!(found(&text[..end]).contains(&"anova1"), "“{}”", &text[..end]);
        }
    }

    #[test]
    fn other_texts_describe_no_analysis() {
        for typed in ["", "  ", "zzz", "le", "quel test", "exporter le graphe", "nouveau projet"] {
            assert_eq!(found(typed), Vec::<&str>::new(), "“{typed}”");
        }
    }

    #[test]
    fn the_name_of_an_analysis_finds_it_in_both_languages() {
        for def in registry() {
            let fr = lookup_fr(def.name).unwrap_or(def.name);
            for name in [def.name.to_string(), fr.to_uppercase(), fr.replace('é', "e")] {
                assert!(Search::new(&name).keeps(def), "{name}");
            }
            assert!(Search::new("").keeps(def), "nothing typed: {}", def.id);
        }
    }
}

use crate::config::WritingContext;
use crate::linguistic::match_case;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseEdit {
    pub original: String,
    pub replacement: String,
    pub reason: String,
}

struct SimplificationRule {
    pattern: &'static str,
    replacement: &'static str,
    reason: &'static str,
    /// When false, skipped in academic/research contexts to preserve domain formality.
    apply_in_academic: bool,
}

const SIMPLIFICATION_RULES: &[SimplificationRule] = &[
    // Multi-word complex expressions first (longest match wins).
    SimplificationRule {
        pattern: r"(?i)\butilization of the aforementioned methodology\b",
        replacement: "using this method",
        reason: "simplify unnecessarily complex phrasing",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bfacilitates the implementation of\b",
        replacement: "helps establish",
        reason: "replace nominalized bureaucratic verb phrase",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\ban effective operational framework\b",
        replacement: "an effective way of working",
        reason: "simplify abstract corporate phrasing",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\butilization of\b",
        replacement: "using",
        reason: "replace nominalization with direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bthe aforementioned\b",
        replacement: "this",
        reason: "replace stiff legalese pointer",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bdue to the fact that\b",
        replacement: "because",
        reason: "remove redundant wordiness",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bin light of the fact that\b",
        replacement: "because",
        reason: "remove redundant wordiness",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bdespite the fact that\b",
        replacement: "although",
        reason: "remove redundant wordiness",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bin the event that\b",
        replacement: "if",
        reason: "simplify conditional phrase",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bin order to\b",
        replacement: "to",
        reason: "remove filler words",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bfor the purpose of\b",
        replacement: "for",
        reason: "remove wordy prepositional phrase",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bat this point in time\b",
        replacement: "now",
        reason: "remove temporal wordiness",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bat the present time\b",
        replacement: "currently",
        reason: "remove temporal wordiness",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\buntil such time as\b",
        replacement: "until",
        reason: "remove wordiness",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bin close proximity to\b",
        replacement: "near",
        reason: "replace wordy spatial phrase",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bhas the ability to\b",
        replacement: "can",
        reason: "replace wordy modal paraphrase",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bhave the ability to\b",
        replacement: "can",
        reason: "replace wordy modal paraphrase",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\ba large number of\b",
        replacement: "many",
        reason: "replace wordy quantifier",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\ba plethora of\b",
        replacement: "many",
        reason: "replace inflated quantifier",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\ba myriad of\b",
        replacement: "many",
        reason: "replace inflated quantifier",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bon a daily basis\b",
        replacement: "daily",
        reason: "remove redundant phrasing",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\btake into consideration\b",
        replacement: "consider",
        reason: "replace nominalized phrase with direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bmake a decision\b",
        replacement: "decide",
        reason: "replace nominalized phrase with direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bwith regard to\b",
        replacement: "about",
        reason: "simplify prepositional phrase",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bprior to\b",
        replacement: "before",
        reason: "simplify stiff preposition",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bsubsequent to\b",
        replacement: "after",
        reason: "simplify stiff preposition",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bendeavor to\b",
        replacement: "try to",
        reason: "simplify stiff verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bascertain whether\b",
        replacement: "determine whether",
        reason: "simplify archaic verb",
        apply_in_academic: true,
    },
    // Single-word stiff/inflated verbs (preserving inflection).
    SimplificationRule {
        pattern: r"(?i)\butilize\b",
        replacement: "use",
        reason: "prefer simpler direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\butilizes\b",
        replacement: "uses",
        reason: "prefer simpler direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\butilized\b",
        replacement: "used",
        reason: "prefer simpler direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\butilizing\b",
        replacement: "using",
        reason: "prefer simpler direct verb",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bcommence\b",
        replacement: "begin",
        reason: "prefer simpler direct verb",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bcommenced\b",
        replacement: "began",
        reason: "prefer simpler direct verb",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bdelve into\b",
        replacement: "examine",
        reason: "replace overused rhetorical phrasing",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bdelves into\b",
        replacement: "examines",
        reason: "replace overused rhetorical phrasing",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bdelving into\b",
        replacement: "examining",
        reason: "replace overused rhetorical phrasing",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\ba wide range of\b",
        replacement: "many",
        reason: "replace abstract filler quantifier",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\ba wide variety of\b",
        replacement: "many",
        reason: "replace abstract filler quantifier",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bserves as a\b",
        replacement: "acts as a",
        reason: "replace stiff abstract copula",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bplays a crucial role in\b",
        replacement: "shapes",
        reason: "replace abstract cliché with direct verb",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bplays a pivotal role in\b",
        replacement: "shapes",
        reason: "replace abstract cliché with direct verb",
        apply_in_academic: false,
    },
    SimplificationRule {
        pattern: r"(?i)\bwhen it comes to\b",
        replacement: "for",
        reason: "remove conversational padding",
        apply_in_academic: true,
    },
    SimplificationRule {
        pattern: r"(?i)\bin terms of\b",
        replacement: "for",
        reason: "trim abstract prepositional filler",
        apply_in_academic: false,
    },
];

static COMPILED_SIMPLIFICATIONS: LazyLock<Vec<(&'static SimplificationRule, Regex)>> =
    LazyLock::new(|| {
        SIMPLIFICATION_RULES
            .iter()
            .map(|r| (r, Regex::new(r.pattern).expect("valid simplification regex")))
            .collect()
    });

/// Simplify unnecessarily complicated language while preserving capitalization, technical terms
/// (which are already masked as sentinels), and context-appropriate formality.
pub fn simplify_complex_language(
    masked_text: &str,
    context: WritingContext,
) -> (String, Vec<PhraseEdit>) {
    let is_academic = matches!(context, WritingContext::Academic | WritingContext::Research);
    let mut current = masked_text.to_string();
    let mut edits = Vec::new();

    for (rule, re) in COMPILED_SIMPLIFICATIONS.iter() {
        if is_academic && !rule.apply_in_academic {
            continue;
        }
        let next = re
            .replace_all(&current, |caps: &regex::Captures| {
                let matched = caps.get(0).unwrap().as_str();
                let repl = match_case(matched, rule.replacement);
                edits.push(PhraseEdit {
                    original: matched.to_string(),
                    replacement: repl.clone(),
                    reason: rule.reason.to_string(),
                });
                repl
            })
            .into_owned();
        current = next;
    }

    (current, edits)
}

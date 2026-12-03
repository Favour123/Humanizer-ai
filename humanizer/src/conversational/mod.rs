use crate::config::WritingContext;
use crate::humanizer::vocabulary::PhraseEdit;
use crate::linguistic::contractions::contract_for_conversational;
use crate::linguistic::match_case;
use regex::Regex;
use std::sync::LazyLock;

struct ConvRule {
    pattern: &'static str,
    replacement: &'static str,
    reason: &'static str,
}

const CONVERSATIONAL_RULES: &[ConvRule] = &[
    ConvRule {
        pattern: r"(?i)\bFurthermore,",
        replacement: "Also,",
        reason: "use natural conversational transition",
    },
    ConvRule {
        pattern: r"(?i)\bMoreover,",
        replacement: "Also,",
        reason: "use natural conversational transition",
    },
    ConvRule {
        pattern: r"(?i)\bAdditionally,",
        replacement: "Also,",
        reason: "use natural conversational transition",
    },
    ConvRule {
        pattern: r"(?i)\bConsequently,",
        replacement: "As a result,",
        reason: "soften stiff formal transition",
    },
    ConvRule {
        pattern: r"(?i)\bNevertheless,",
        replacement: "Still,",
        reason: "use natural conversational contrast",
    },
    ConvRule {
        pattern: r"(?i)\bNonetheless,",
        replacement: "Still,",
        reason: "use natural conversational contrast",
    },
    ConvRule {
        pattern: r"(?i)\bHence,",
        replacement: "So,",
        reason: "use natural conversational transition",
    },
    ConvRule {
        pattern: r"(?i)\bIn conclusion,",
        replacement: "Overall,",
        reason: "replace textbook essay wrap-up",
    },
    ConvRule {
        pattern: r"(?i)\bapproximately\b",
        replacement: "about",
        reason: "prefer everyday wording",
    },
    ConvRule {
        pattern: r"(?i)\bsufficient\b",
        replacement: "enough",
        reason: "prefer everyday wording",
    },
    ConvRule {
        pattern: r"(?i)\bnumerous\b",
        replacement: "many",
        reason: "prefer everyday wording",
    },
    ConvRule {
        pattern: r"(?i)\bobtain\b",
        replacement: "get",
        reason: "prefer everyday wording",
    },
];

static COMPILED_CONV_RULES: LazyLock<Vec<(&'static ConvRule, Regex)>> = LazyLock::new(|| {
    CONVERSATIONAL_RULES
        .iter()
        .map(|r| (r, Regex::new(r.pattern).expect("valid conversational regex")))
        .collect()
});

/// Apply conversational, blog, social media, and creative naturalness rules.
pub fn apply_conversational_rules(
    masked_text: &str,
    context: WritingContext,
    allow_contractions: bool,
) -> (String, Vec<PhraseEdit>) {
    let mut current = masked_text.to_string();
    let mut edits = Vec::new();

    for (rule, re) in COMPILED_CONV_RULES.iter() {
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

    if allow_contractions
        && matches!(
            context,
            WritingContext::Conversational
                | WritingContext::SocialMedia
                | WritingContext::Blog
                | WritingContext::Creative
        )
    {
        let contracted = contract_for_conversational(&current);
        for c in contracted.edits {
            edits.push(PhraseEdit {
                original: c.original,
                replacement: c.replacement,
                reason: c.reason,
            });
        }
        current = contracted.text;
    }

    (current, edits)
}

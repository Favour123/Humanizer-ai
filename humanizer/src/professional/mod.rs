use crate::config::WritingContext;
use crate::humanizer::vocabulary::PhraseEdit;
use crate::linguistic::match_case;
use regex::Regex;
use std::sync::LazyLock;

struct ProfRule {
    pattern: &'static str,
    replacement: &'static str,
    reason: &'static str,
}

const PROFESSIONAL_RULES: &[ProfRule] = &[
    ProfRule {
        pattern: r"(?i)\bat your earliest convenience\b",
        replacement: "when you have a chance",
        reason: "use natural professional phrasing",
    },
    ProfRule {
        pattern: r"(?i)\bin the near future\b",
        replacement: "soon",
        reason: "replace vague corporate filler",
    },
    ProfRule {
        pattern: r"(?i)\bmoving forward,\s*",
        replacement: "Next, ",
        reason: "replace corporate cliché transition",
    },
    ProfRule {
        pattern: r"(?i)\bleverage our\b",
        replacement: "use our",
        reason: "replace corporate buzzword with plain verb",
    },
    ProfRule {
        pattern: r"(?i)\bleverage the\b",
        replacement: "use the",
        reason: "replace corporate buzzword with plain verb",
    },
    ProfRule {
        pattern: r"(?i)\bsynergize\b",
        replacement: "collaborate",
        reason: "replace corporate buzzword",
    },
    ProfRule {
        pattern: r"(?i)\bcircle back\b",
        replacement: "follow up",
        reason: "use clearer workplace phrasing",
    },
    ProfRule {
        pattern: r"(?i)\btouch base\b",
        replacement: "check in",
        reason: "use clearer workplace phrasing",
    },
    ProfRule {
        pattern: r"(?i)\bunlock (?:your|our|the) full potential\b",
        replacement: "improve results",
        reason: "replace generic motivational cliché",
    },
    ProfRule {
        pattern: r"(?i)\bI am writing to express my interest in\b",
        replacement: "I am applying for",
        reason: "make cover-letter opening direct",
    },
];

static COMPILED_PROF_RULES: LazyLock<Vec<(&'static ProfRule, Regex)>> = LazyLock::new(|| {
    PROFESSIONAL_RULES
        .iter()
        .map(|r| (r, Regex::new(r.pattern).expect("valid professional regex")))
        .collect()
});

static RE_ADVISED_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(please be advised that )([a-z])").unwrap());

/// Apply professional, business, email, job-application, and LinkedIn clarity rules.
pub fn apply_professional_rules(
    masked_text: &str,
    _context: WritingContext,
) -> (String, Vec<PhraseEdit>) {
    let mut current = masked_text.to_string();
    let mut edits = Vec::new();

    // Strip bureaucratic prefix while preserving sentence-start capitalization.
    current = RE_ADVISED_PREFIX
        .replace_all(&current, |caps: &regex::Captures| {
            let prefix = caps.get(1).unwrap().as_str();
            let next_ch = caps.get(2).unwrap().as_str();
            let was_upper = prefix
                .chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false);
            edits.push(PhraseEdit {
                original: prefix.trim_end().to_string(),
                replacement: String::new(),
                reason: "remove stiff bureaucratic email filler".to_string(),
            });
            if was_upper {
                next_ch.to_uppercase()
            } else {
                next_ch.to_string()
            }
        })
        .into_owned();

    for (rule, re) in COMPILED_PROF_RULES.iter() {
        let next = re
            .replace_all(&current, |caps: &regex::Captures| {
                let matched = caps.get(0).unwrap().as_str();
                let repl = if rule.replacement.is_empty() {
                    String::new()
                } else {
                    match_case(matched, rule.replacement)
                };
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

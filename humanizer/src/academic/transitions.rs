use crate::linguistic::tokenizer::word_tokens;
use crate::protection::is_sentinel;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscourseRelation {
    Addition,
    CauseEffect,
    Contrast,
    Comparison,
    Illustration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitionInsertion {
    pub transition: String,
    pub relation: DiscourseRelation,
    pub sentence_index: usize,
}

pub const TRANSITIONS_ADDITION: &[&str] = &["Moreover", "Furthermore", "Additionally", "In addition"];
pub const TRANSITIONS_CAUSE_EFFECT: &[&str] = &["Therefore", "Consequently", "Hence", "As a result"];
pub const TRANSITIONS_CONTRAST: &[&str] = &["However", "Nevertheless", "Nonetheless", "In contrast"];
pub const TRANSITIONS_COMPARISON: &[&str] = &["Similarly"];
pub const TRANSITIONS_ILLUSTRATION: &[&str] = &["For instance", "In particular"];

const EXISTING_OPENERS: &[&str] = &[
    "moreover",
    "furthermore",
    "additionally",
    "therefore",
    "consequently",
    "hence",
    "nevertheless",
    "nonetheless",
    "however",
    "in contrast",
    "similarly",
    "for instance",
    "for example",
    "in particular",
    "as a result",
    "in addition",
    "thus",
    "meanwhile",
    "instead",
    "otherwise",
    "first",
    "second",
    "third",
    "finally",
    "and",
    "but",
    "so",
    "yet",
    "or",
    "although",
    "though",
    "while",
    "whereas",
    "because",
    "since",
    "if",
    "unless",
];

/// Infer whether sentence `curr` has a supported logical discourse relationship with `prev`.
/// Returns `None` if no clear logical relationship warrants inserting an academic transition.
pub fn infer_discourse_relation(prev: &str, curr: &str) -> Option<DiscourseRelation> {
    if starts_with_transition_or_conjunction(curr) {
        return None;
    }

    let curr_words = word_tokens(curr);
    let prev_words = word_tokens(prev);
    if curr_words.len() < 5 || prev_words.len() < 4 {
        return None;
    }

    let curr_lower = curr.to_ascii_lowercase();
    let prev_lower = prev.to_ascii_lowercase();

    // 1. Contrast: curr introduces limitations, exceptions, challenges, or polarity shift.
    let contrast_cues = [
        "limitation",
        "limitations",
        "challenge",
        "challenges",
        "drawback",
        "drawbacks",
        "exception",
        "remains difficult",
        "remain difficult",
        "did not",
        "does not",
        "do not",
        "cannot",
        "failed to",
        "rarely",
        "few studies",
        "little evidence",
        "contrary",
        "differ",
        "differs",
        "differed",
        "unlike",
        "smaller",
        "slower",
        "higher cost",
    ];
    if contrast_cues.iter().any(|c| curr_lower.contains(c))
        && !contrast_cues.iter().any(|c| prev_lower.contains(c))
    {
        return Some(DiscourseRelation::Contrast);
    }

    // 2. Cause-Effect: curr describes a downstream outcome, consequence, or conclusion.
    let cause_cues = [
        "this leads",
        "this led",
        "this reduces",
        "this reduced",
        "this improves",
        "this improved",
        "this enables",
        "this enabled",
        "this allows",
        "this allowed",
        "this suggests",
        "this indicates",
        "the findings suggest",
        "the results suggest",
        "the results indicate",
        "the data indicate",
        "researchers should",
        "practitioners should",
        "teams can",
        "accuracy increased",
        "latency decreased",
        "errors decreased",
    ];
    if cause_cues.iter().any(|c| curr_lower.contains(c)) {
        return Some(DiscourseRelation::CauseEffect);
    }

    // 3. Illustration: curr narrows from a general claim to a specific case, group, or subset.
    let illustration_cues = [
        "in one study",
        "in our sample",
        "in this case",
        "among participants",
        "a specific",
        "one notable",
        "specific cases",
        "subset of",
        "for older",
        "for younger",
        "for smaller",
        "for larger",
    ];
    if illustration_cues.iter().any(|c| curr_lower.contains(c)) {
        return Some(DiscourseRelation::Illustration);
    }

    // 4. Comparison: curr draws a parallel to another group/method/condition.
    let comparison_cues = [
        "the second group",
        "another study",
        "a comparable",
        "parallel results",
        "the same pattern",
        "consistent with",
        "mirroring",
        "likewise",
    ];
    if comparison_cues.iter().any(|c| curr_lower.contains(c)) {
        return Some(DiscourseRelation::Comparison);
    }

    // 5. Addition: curr extends the same topic (shared content-word overlap) with supporting detail.
    let prev_content: HashSet<&str> = prev_words
        .iter()
        .filter(|w| w.lower.len() >= 5)
        .map(|w| w.lower.as_str())
        .collect();
    let shared = curr_words
        .iter()
        .filter(|w| w.lower.len() >= 5 && prev_content.contains(w.lower.as_str()))
        .count();

    let addition_cues = [
        "also",
        "further",
        "additional",
        "supporting",
        "confirms",
        "confirmed",
        "extends",
        "extended",
        "strengthens",
    ];
    if shared >= 1 && addition_cues.iter().any(|c| curr_lower.contains(c)) {
        return Some(DiscourseRelation::Addition);
    }

    None
}

/// Apply logically justified academic transitions to a paragraph's sentences.
/// Never inserts on consecutive sentences or repeats the same transition within a paragraph.
pub fn insert_academic_transitions<R: Rng>(
    sentences: &[String],
    probability: f64,
    rng: &mut R,
) -> (Vec<String>, Vec<TransitionInsertion>) {
    if sentences.len() < 2 || probability <= 0.0 {
        return (sentences.to_vec(), Vec::new());
    }

    let mut out = Vec::with_capacity(sentences.len());
    let mut insertions = Vec::new();
    let mut used_transitions: HashSet<&'static str> = HashSet::new();
    let mut prev_had_transition = starts_with_transition_or_conjunction(&sentences[0]);

    out.push(sentences[0].clone());

    for i in 1..sentences.len() {
        let prev = &sentences[i - 1];
        let curr = &sentences[i];

        if prev_had_transition || starts_with_transition_or_conjunction(curr) {
            prev_had_transition = starts_with_transition_or_conjunction(curr);
            out.push(curr.clone());
            continue;
        }

        if let Some(relation) = infer_discourse_relation(prev, curr) {
            if rng.gen::<f64>() <= probability {
                let pool = candidates_for_relation(relation);
                let available: Vec<&'static str> = pool
                    .iter()
                    .copied()
                    .filter(|t| !used_transitions.contains(t))
                    .collect();

                if !available.is_empty() {
                    let chosen = available[rng.gen_range(0..available.len())];
                    used_transitions.insert(chosen);
                    let rewritten = prepend_transition(chosen, curr);
                    insertions.push(TransitionInsertion {
                        transition: chosen.to_string(),
                        relation,
                        sentence_index: i,
                    });
                    out.push(rewritten);
                    prev_had_transition = true;
                    continue;
                }
            }
        }

        prev_had_transition = false;
        out.push(curr.clone());
    }

    (out, insertions)
}

pub fn starts_with_transition_or_conjunction(sentence: &str) -> bool {
    let lower = sentence.trim_start().to_ascii_lowercase();
    EXISTING_OPENERS.iter().any(|&op| {
        lower.starts_with(op)
            && lower[op.len()..].starts_with(|c: char| c == ',' || c == ' ' || c == ';')
    })
}

fn candidates_for_relation(relation: DiscourseRelation) -> &'static [&'static str] {
    match relation {
        DiscourseRelation::Addition => TRANSITIONS_ADDITION,
        DiscourseRelation::CauseEffect => TRANSITIONS_CAUSE_EFFECT,
        DiscourseRelation::Contrast => TRANSITIONS_CONTRAST,
        DiscourseRelation::Comparison => TRANSITIONS_COMPARISON,
        DiscourseRelation::Illustration => TRANSITIONS_ILLUSTRATION,
    }
}

fn prepend_transition(transition: &str, sentence: &str) -> String {
    let trimmed = sentence.trim_start();
    if trimmed.is_empty() {
        return sentence.to_string();
    }

    // Determine whether the first word should be lowercased after "<Transition>, ".
    let first_word = trimmed
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':')
        .next()
        .unwrap_or("");

    let keep_upper = first_word == "I"
        || first_word.starts_with("I'")
        || is_sentinel(first_word)
        || (first_word.len() > 1
            && first_word
                .chars()
                .filter(|c| c.is_alphabetic())
                .all(|c| c.is_uppercase()))
        || is_likely_proper_noun_opener(first_word);

    if keep_upper {
        format!("{transition}, {trimmed}")
    } else {
        let mut chars = trimmed.chars();
        if let Some(first) = chars.next() {
            let lowered: String = first.to_lowercase().collect();
            format!("{transition}, {lowered}{}", chars.as_str())
        } else {
            trimmed.to_string()
        }
    }
}

fn is_likely_proper_noun_opener(word: &str) -> bool {
    let common_sentence_starters = [
        "The", "This", "These", "Those", "That", "A", "An", "Our", "Their", "Its", "His", "Her",
        "We", "They", "He", "She", "It", "Some", "Many", "Few", "Several", "Most", "All", "Each",
        "Every", "Researchers", "Authors", "Scientists", "Engineers", "Analysts", "Teams",
        "Participants", "Students", "Users", "Models", "Systems", "Methods", "Results", "Data",
        "Findings", "Evidence", "Analysis", "Accuracy", "Latency", "Errors", "Performance", "In",
        "On", "At", "For", "From", "With", "Without", "During", "After", "Before", "Among",
        "Across", "Within", "Under", "Over", "Between", "By", "To", "One", "Two", "Another",
        "Specific", "Additional", "Parallel", "Practitioners",
    ];
    !common_sentence_starters.contains(&word)
        && word
            .chars()
            .next()
            .map(|c| c.is_uppercase())
            .unwrap_or(false)
}

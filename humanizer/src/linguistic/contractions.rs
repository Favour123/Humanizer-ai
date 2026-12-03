use crate::linguistic::match_case;
use crate::linguistic::morphology::is_past_participle;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// Record of a single contraction expansion or contraction operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractionEdit {
    pub original: String,
    pub replacement: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractionResult {
    pub text: String,
    pub edits: Vec<ContractionEdit>,
}

// Match alphabetic word containing straight (') or curly (’) apostrophe, followed optionally by the next word for context disambiguation.
static RE_CONTRACTION_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Za-z]+['’][A-Za-z]+)\b").unwrap());

static RE_NEXT_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s+([A-Za-z]+)").unwrap());

/// Unambiguous English contractions -> expanded forms (lowercase).
const UNAMBIGUOUS_EXPANSIONS: &[(&str, &str)] = &[
    ("can't", "cannot"),
    ("won't", "will not"),
    ("shan't", "shall not"),
    ("don't", "do not"),
    ("doesn't", "does not"),
    ("didn't", "did not"),
    ("isn't", "is not"),
    ("aren't", "are not"),
    ("wasn't", "was not"),
    ("weren't", "were not"),
    ("hasn't", "has not"),
    ("haven't", "have not"),
    ("hadn't", "had not"),
    ("couldn't", "could not"),
    ("wouldn't", "would not"),
    ("shouldn't", "should not"),
    ("mustn't", "must not"),
    ("mightn't", "might not"),
    ("needn't", "need not"),
    ("oughtn't", "ought not"),
    ("i'm", "i am"),
    ("you're", "you are"),
    ("we're", "we are"),
    ("they're", "they are"),
    ("i've", "i have"),
    ("you've", "you have"),
    ("we've", "we have"),
    ("they've", "they have"),
    ("who've", "who have"),
    ("would've", "would have"),
    ("could've", "could have"),
    ("should've", "should have"),
    ("might've", "might have"),
    ("must've", "must have"),
    ("i'll", "i will"),
    ("you'll", "you will"),
    ("he'll", "he will"),
    ("she'll", "she will"),
    ("it'll", "it will"),
    ("we'll", "we will"),
    ("they'll", "they will"),
    ("that'll", "that will"),
    ("there'll", "there will"),
    ("who'll", "who will"),
    ("what'll", "what will"),
    ("let's", "let us"),
    ("y'all", "you all"),
    ("ma'am", "madam"),
    ("ain't", "is not"),
];

/// Subjects that legitimately contract `is` / `has` as `'s` (unlike arbitrary possessives like `John's`).
const AMBIGUOUS_S_SUBJECTS: &[&str] = &[
    "it", "he", "she", "that", "there", "here", "what", "who", "where", "when", "why", "how",
];

/// Subjects that legitimately contract `would` / `had` as `'d`.
const AMBIGUOUS_D_SUBJECTS: &[&str] = &[
    "i", "you", "he", "she", "it", "we", "they", "who", "there", "that",
];

/// Expand English contractions with case preservation, apostrophe normalization,
/// possessive protection (`John's research`), and context-dependent disambiguation
/// for `'s` (`is` vs `has`) and `'d` (`would` vs `had`).
pub fn expand_contractions(text: &str) -> ContractionResult {
    let mut out = String::with_capacity(text.len() + 32);
    let mut edits = Vec::new();
    let mut last_end = 0usize;

    for caps in RE_CONTRACTION_TOKEN.captures_iter(text) {
        let m = caps.get(1).unwrap();
        let raw = m.as_str();
        let normalized = raw.replace('’', "'").to_ascii_lowercase();

        // Preserve non-contraction fixed terms like "o'clock".
        if normalized == "o'clock" {
            continue;
        }

        let after_slice = &text[m.end()..];
        let next_word = RE_NEXT_WORD
            .captures(after_slice)
            .and_then(|c| c.get(1))
            .map(|w| w.as_str().to_ascii_lowercase());

        let expanded_opt: Option<(String, &'static str)> =
            if let Some(&(_, target)) = UNAMBIGUOUS_EXPANSIONS.iter().find(|&&(k, _)| k == normalized) {
                Some((target.to_string(), "unambiguous contraction"))
            } else if let Some(stem) = normalized.strip_suffix("'s") {
                if AMBIGUOUS_S_SUBJECTS.contains(&stem) {
                    let aux = disambiguate_s(next_word.as_deref());
                    let reason = if aux == "has" {
                        "ambiguous 's resolved to 'has' before past participle"
                    } else {
                        "ambiguous 's resolved to 'is'"
                    };
                    Some((format!("{stem} {aux}"), reason))
                } else {
                    // Possessive noun such as "John's research" or "system's latency" -> preserve untouched!
                    None
                }
            } else if let Some(stem) = normalized.strip_suffix("'d") {
                if AMBIGUOUS_D_SUBJECTS.contains(&stem) {
                    let aux = disambiguate_d(next_word.as_deref());
                    let reason = if aux == "had" {
                        "ambiguous 'd resolved to 'had' before past participle/better"
                    } else {
                        "ambiguous 'd resolved to 'would'"
                    };
                    Some((format!("{stem} {aux}"), reason))
                } else {
                    None
                }
            } else {
                None
            };

        if let Some((expanded_lower, reason)) = expanded_opt {
            let expanded = apply_contraction_case(raw, &expanded_lower);
            out.push_str(&text[last_end..m.start()]);
            out.push_str(&expanded);
            last_end = m.end();
            edits.push(ContractionEdit {
                original: raw.to_string(),
                replacement: expanded,
                reason: reason.to_string(),
            });
        }
    }

    out.push_str(&text[last_end..]);
    ContractionResult { text: out, edits }
}

fn disambiguate_s(next_word: Option<&str>) -> &'static str {
    match next_word {
        Some(w) if w == "been" || w == "got" || w == "gotten" || w == "had" => "has",
        Some(w) if is_past_participle(w) => "has",
        _ => "is",
    }
}

fn disambiguate_d(next_word: Option<&str>) -> &'static str {
    match next_word {
        Some("better") | Some("been") | Some("had") | Some("got") | Some("gotten") => "had",
        Some(w) if is_past_participle(w) => "had",
        _ => "would",
    }
}

fn apply_contraction_case(source: &str, replacement: &str) -> String {
    let mut cased = match_case(source, replacement);
    // Ensure English pronoun "I" stays capitalized when source started with "I'" (e.g., "I'll" -> "I will").
    if (source.starts_with("I'") || source.starts_with("I’")) && cased.starts_with("i ") {
        cased.replace_range(0..1, "I");
    }
    cased
}

/// Optionally apply natural, safe contractions for conversational writing contexts.
pub fn contract_for_conversational(text: &str) -> ContractionResult {
    const CONVERSATIONAL_CONTRACTIONS: &[(&str, &str)] = &[
        (r"\b([Cc])annot\b", "$1an't"),
        (r"\b([Dd])o not\b", "$1on't"),
        (r"\b([Dd])oes not\b", "$1oesn't"),
        (r"\b([Dd])id not\b", "$1idn't"),
        (r"\b([Ww])ill not\b", "$1on't"),
        (r"\b([Ii])s not\b", "$1sn't"),
        (r"\b([Aa])re not\b", "$1ren't"),
        (r"\b([Ww])e have\b", "$1e've"),
        (r"\b([Tt])hey are\b", "$1hey're"),
        (r"\b([Ii])t is\b", "$1t's"),
    ];

    let mut current = text.to_string();
    let mut edits = Vec::new();

    for &(pattern, repl) in CONVERSATIONAL_CONTRACTIONS {
        let re = Regex::new(pattern).unwrap();
        let next = re
            .replace_all(&current, |caps: &regex::Captures| {
                let whole = caps.get(0).unwrap().as_str();
                let first = caps.get(1).unwrap().as_str();
                let contracted = repl.replace("$1", first);
                edits.push(ContractionEdit {
                    original: whole.to_string(),
                    replacement: contracted.clone(),
                    reason: "conversational naturalness contraction".to_string(),
                });
                contracted
            })
            .into_owned();
        current = next;
    }

    ContractionResult {
        text: current,
        edits,
    }
}

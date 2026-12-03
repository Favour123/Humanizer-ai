use crate::config::{HumanizerConfig, WritingContext};
use crate::humanizer::vocabulary::PhraseEdit;
use crate::linguistic::match_case;
use regex::Regex;
use std::sync::LazyLock;

static RE_CHATBOT_INTRO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)^(?:(?:Certainly!|Sure!|Of course!|Absolutely!|Great question!)\s*)?(?:Here is [^\n:]{0,80}:|Here's [^\n:]{0,80}:)\s*\n?|^(?:Certainly!|Sure!|Of course!|Absolutely!|Great question!)\s*\n?")
        .unwrap()
});

static RE_CHATBOT_OUTRO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)\n*\s*(?:I hope this helps!?|Let me know if you need anything else\.?|Feel free to ask if you have any(?: other)? questions\.?|Happy to help further!?)\s*$")
        .unwrap()
});

static RE_FILLER_OPENER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(it is important to note that |it is worth noting that |needless to say, |it goes without saying that )([a-z])")
        .unwrap()
});

static RE_REDUNDANT_MODIFIERS: LazyLock<Vec<(Regex, &'static str, &'static str)>> =
    LazyLock::new(|| {
        vec![
            (
                Regex::new(r"(?i)\bvery unique\b").unwrap(),
                "unique",
                "remove redundant intensifier before absolute adjective",
            ),
            (
                Regex::new(r"(?i)\babsolutely essential\b").unwrap(),
                "essential",
                "remove redundant intensifier",
            ),
            (
                Regex::new(r"(?i)\bcompletely revolutionary\b").unwrap(),
                "significant",
                "tone down redundant hype modifier",
            ),
            (
                Regex::new(r"(?i)\btruly remarkable\b").unwrap(),
                "notable",
                "tone down stacked modifier",
            ),
            (
                Regex::new(r"(?i)\bextremely vital\b").unwrap(),
                "vital",
                "remove redundant intensifier",
            ),
            (
                Regex::new(r"(?i)\bbasically essentially\b").unwrap(),
                "essentially",
                "remove duplicate hedge",
            ),
        ]
    });

static RE_SPACED_EM_DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+—\s+").unwrap());
static RE_MULTI_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t]{2,}").unwrap());

/// Apply configurable style cleanups (chatbot framing removal, redundant modifier trimming,
/// throat-clearing removal, and excessive em dash moderation).
pub fn apply_style_rules(
    masked_text: &str,
    context: WritingContext,
    config: &HumanizerConfig,
) -> (String, Vec<PhraseEdit>) {
    let mut current = masked_text.to_string();
    let mut edits = Vec::new();

    // 1. Strip chatbot greeting/closing wrappers when enabled.
    if config.style.avoid_chatbot_framing {
        if let Some(m) = RE_CHATBOT_INTRO.find(&current) {
            edits.push(PhraseEdit {
                original: m.as_str().trim().to_string(),
                replacement: String::new(),
                reason: "remove chatbot greeting prefix".to_string(),
            });
            current = RE_CHATBOT_INTRO.replace(&current, "").into_owned();
        }
        if let Some(m) = RE_CHATBOT_OUTRO.find(&current) {
            edits.push(PhraseEdit {
                original: m.as_str().trim().to_string(),
                replacement: String::new(),
                reason: "remove chatbot closing sign-off".to_string(),
            });
            current = RE_CHATBOT_OUTRO.replace(&current, "").into_owned();
        }
    }

    // 2. Remove throat-clearing meta-openers ("It is important to note that ...") and preserve case.
    if config.style.avoid_generic_introductions {
        let next = RE_FILLER_OPENER
            .replace_all(&current, |caps: &regex::Captures| {
                let prefix = caps.get(1).unwrap().as_str();
                let next_char = caps.get(2).unwrap().as_str();
                let was_upper = prefix
                    .chars()
                    .next()
                    .map(|c| c.is_uppercase())
                    .unwrap_or(false);
                let out_char = if was_upper {
                    next_char.to_uppercase()
                } else {
                    next_char.to_string()
                };
                edits.push(PhraseEdit {
                    original: prefix.trim_end().to_string(),
                    replacement: String::new(),
                    reason: "remove throat-clearing filler opener".to_string(),
                });
                out_char
            })
            .into_owned();
        current = next;
    }

    // 3. Trim redundant stacked modifiers.
    for (re, repl, reason) in RE_REDUNDANT_MODIFIERS.iter() {
        let next = re
            .replace_all(&current, |caps: &regex::Captures| {
                let matched = caps.get(0).unwrap().as_str();
                let out = match_case(matched, repl);
                edits.push(PhraseEdit {
                    original: matched.to_string(),
                    replacement: out.clone(),
                    reason: (*reason).to_string(),
                });
                out
            })
            .into_owned();
        current = next;
    }

    // 4. Moderate excessive em dashes when density exceeds the context threshold.
    if config.style.avoid_unnecessary_em_dashes {
        let profile = config.effective_profile(context);
        let max_rate = profile.max_em_dashes_per_100_words.unwrap_or(1.0);
        let words = current.split_whitespace().count().max(1);
        let em_count = RE_SPACED_EM_DASH.find_iter(&current).count();
        let rate = (em_count as f64) * 100.0 / (words as f64);

        if em_count >= 2 && rate > max_rate {
            // Convert excess spaced em dashes (every second one) into commas for calmer rhythm.
            let mut seen = 0usize;
            let next = RE_SPACED_EM_DASH
                .replace_all(&current, |caps: &regex::Captures| {
                    seen += 1;
                    if seen % 2 == 0 {
                        edits.push(PhraseEdit {
                            original: caps.get(0).unwrap().as_str().to_string(),
                            replacement: ", ".to_string(),
                            reason: "reduce excessive em dash density".to_string(),
                        });
                        ", ".to_string()
                    } else {
                        caps.get(0).unwrap().as_str().to_string()
                    }
                })
                .into_owned();
            current = next;
        }
    }

    // Normalize accidental repeated horizontal spaces without touching leading indentation or newlines.
    let cleaned_lines: Vec<String> = current
        .lines()
        .map(|line| {
            let trimmed_start_len = line.len() - line.trim_start_matches([' ', '\t']).len();
            let indent = &line[..trimmed_start_len];
            let body = RE_MULTI_SPACE.replace_all(&line[trimmed_start_len..], " ");
            format!("{indent}{}", body.trim_end())
        })
        .collect();
    current = cleaned_lines.join("\n").trim().to_string();

    (current, edits)
}

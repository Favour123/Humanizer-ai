use crate::analyzer::ai_patterns::is_passive_sentence;
use crate::linguistic::morphology::{
    is_plural_noun, is_transitive_verb, lemmatize_verb, past_participle, VerbInflection,
};
use crate::linguistic::pos::{tag_sentence_tokens, PosTag};
use crate::linguistic::tokenizer::{tokenize_lossless, TokenKind};
use crate::protection::is_sentinel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassiveConversion {
    pub original: String,
    pub converted: String,
    pub verb_lemma: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClauseTense {
    SimplePresent,
    SimplePast,
    PresentContinuous,
    PastContinuous,
    PresentPerfect,
    PastPerfect,
    Modal(usize), // index of modal word in words slice
}

/// Conservatively convert a simple, unambiguous active-voice declarative sentence into passive voice.
///
/// Design principle: grammatical correctness and naturalness ALWAYS win over coverage.
/// Returns `None` if the sentence:
/// - is already passive, a question, an exclamation, or contains complex subclauses/conjunctions,
/// - uses an intransitive, copular, or unknown verb,
/// - begins with existential "there",
/// - lacks a clean `[Subject NP] + [Verb Complex] + [Object NP]` structure.
pub fn try_convert_to_passive(sentence: &str) -> Option<PassiveConversion> {
    let trimmed = sentence.trim();
    if !trimmed.ends_with('.') || trimmed.ends_with("...") {
        return None;
    }
    // Skip complex punctuation, quotes, parentheticals, or multi-clause markers.
    if trimmed.contains(',')
        || trimmed.contains(';')
        || trimmed.contains(':')
        || trimmed.contains('?')
        || trimmed.contains('!')
        || trimmed.contains('"')
        || trimmed.contains('“')
        || trimmed.contains('(')
        || trimmed.contains('—')
    {
        return None;
    }
    if is_passive_sentence(trimmed) {
        return None;
    }

    let body = trimmed.trim_end_matches('.');
    let raw_tokens = tokenize_lossless(body);
    let tagged = tag_sentence_tokens(&raw_tokens);
    let words: Vec<_> = tagged
        .into_iter()
        .filter(|t| {
            matches!(
                t.token.kind,
                TokenKind::Word | TokenKind::Number | TokenKind::Sentinel
            )
        })
        .collect();

    if words.len() < 3 || words.len() > 14 {
        return None;
    }

    // Reject existential "there", questions, imperatives, or subordinating conjunctions.
    let first_lower = words[0].token.lower.as_str();
    if matches!(
        first_lower,
        "there" | "here" | "who" | "what" | "where" | "when" | "why" | "how" | "please" | "let"
    ) {
        return None;
    }

    let forbidden_clause_words = [
        "that", "which", "who", "whom", "whose", "because", "although", "though", "while",
        "whereas", "if", "unless", "when", "since", "and", "or", "but", "not", "never", "neither",
        "nor", "to", "as",
    ];
    if words
        .iter()
        .any(|w| forbidden_clause_words.contains(&w.token.lower.as_str()))
    {
        return None;
    }

    // 1. Parse Subject NP at the start (1..=4 tokens):
    //    either a single pronoun (we/they/he/she/I/it) OR optional determiner + optional adj/noun modifiers + head noun.
    let (subj_end, subj_tokens) = parse_noun_phrase(&words, 0)?;
    if subj_end >= words.len() {
        return None;
    }

    // 2. Parse Verb Complex starting at `subj_end`.
    let (verb_end, verb_base, tense) = parse_verb_complex(&words, subj_end)?;
    if verb_end >= words.len() {
        return None;
    }

    // Must be a known transitive verb.
    if !is_transitive_verb(&verb_base) {
        return None;
    }

    // 3. Parse Object NP starting at `verb_end`.
    let (obj_end, obj_tokens) = parse_noun_phrase(&words, verb_end)?;
    // Reject reflexive objects ("themselves", "itself") or empty objects.
    if obj_tokens
        .iter()
        .any(|t| t.token.lower.ends_with("self") || t.token.lower.ends_with("selves"))
    {
        return None;
    }

    // Optional trailing prepositional phrase (e.g. "in the laboratory", "over three weeks").
    let trailing_tokens = &words[obj_end..];
    if !trailing_tokens.is_empty() {
        if trailing_tokens[0].pos != PosTag::Preposition || trailing_tokens.len() < 2 {
            return None;
        }
    }

    // 4. Determine grammatical number of the promoted Object NP (which becomes the new Subject).
    let obj_head = obj_tokens.last()?;
    let obj_is_plural = if obj_tokens.len() == 1 && obj_head.pos == PosTag::Pronoun {
        matches!(obj_head.token.lower.as_str(), "us" | "them" | "you")
    } else {
        is_plural_noun(&obj_head.token.lower)
    };

    // 5. Build passive auxiliary + past participle preserving tense and number agreement.
    let pp = past_participle(&verb_base);
    let passive_vp = match tense {
        ClauseTense::SimplePresent => {
            let aux = if obj_is_plural { "are" } else { "is" };
            format!("{aux} {pp}")
        }
        ClauseTense::SimplePast => {
            let aux = if obj_is_plural { "were" } else { "was" };
            format!("{aux} {pp}")
        }
        ClauseTense::PresentContinuous => {
            let aux = if obj_is_plural { "are" } else { "is" };
            format!("{aux} being {pp}")
        }
        ClauseTense::PastContinuous => {
            let aux = if obj_is_plural { "were" } else { "was" };
            format!("{aux} being {pp}")
        }
        ClauseTense::PresentPerfect => {
            let aux = if obj_is_plural { "have" } else { "has" };
            format!("{aux} been {pp}")
        }
        ClauseTense::PastPerfect => format!("had been {pp}"),
        ClauseTense::Modal(idx) => {
            let modal = &words[idx].token.lower;
            format!("{modal} be {pp}")
        }
    };

    // 6. Format new subject (promoted object) and agent phrase ("by <subject>").
    let promoted_subject = format_promoted_subject(obj_tokens);
    let agent_phrase = format_agent_phrase(subj_tokens);

    let mut result = format!("{promoted_subject} {passive_vp} by {agent_phrase}");
    if !trailing_tokens.is_empty() {
        let tail: Vec<&str> = trailing_tokens
            .iter()
            .map(|t| t.token.text.as_str())
            .collect();
        result.push(' ');
        result.push_str(&tail.join(" "));
    }
    result.push('.');

    Some(PassiveConversion {
        original: trimmed.to_string(),
        converted: result,
        verb_lemma: verb_base,
    })
}

fn parse_noun_phrase<'a>(
    words: &'a [crate::linguistic::pos::TaggedToken],
    start: usize,
) -> Option<(usize, &'a [crate::linguistic::pos::TaggedToken])> {
    if start >= words.len() {
        return None;
    }

    // Single personal pronoun NP.
    if words[start].pos == PosTag::Pronoun {
        return Some((start + 1, &words[start..start + 1]));
    }

    let mut i = start;
    // Optional determiner.
    if i < words.len() && words[i].pos == PosTag::Determiner {
        i += 1;
    }

    let content_start = i;
    // Up to 3 modifiers/nouns (adjectives, nouns, proper nouns, numbers, sentinels).
    while i < words.len() && (i - start) < 4 {
        let w = &words[i];
        let is_np_word = matches!(
            w.pos,
            PosTag::Adjective | PosTag::Noun | PosTag::ProperNoun | PosTag::Number | PosTag::Sentinel
        );
        // Stop if we hit a clear verb/aux/modal after already collecting at least one head noun.
        if i > content_start
            && matches!(w.pos, PosTag::Verb | PosTag::Auxiliary | PosTag::Modal)
        {
            break;
        }
        // Also stop if `start == 0` and this word is a known verb form following a noun head.
        if start == 0
            && i > content_start
            && lemmatize_verb(&w.token.lower).is_some()
            && !matches!(w.pos, PosTag::Adjective)
        {
            break;
        }
        if !is_np_word {
            break;
        }
        i += 1;
    }

    if i == content_start {
        return None;
    }

    // Last word of NP should not be a bare adjective if followed by nothing.
    Some((i, &words[start..i]))
}

fn parse_verb_complex(
    words: &[crate::linguistic::pos::TaggedToken],
    start: usize,
) -> Option<(usize, String, ClauseTense)> {
    if start >= words.len() {
        return None;
    }

    let w0 = &words[start];

    // Modal + base verb (e.g. "will conduct", "can replicate").
    if w0.pos == PosTag::Modal && start + 1 < words.len() {
        let w1 = &words[start + 1];
        if let Some((base, VerbInflection::Base)) = lemmatize_verb(&w1.token.lower) {
            return Some((start + 2, base, ClauseTense::Modal(start)));
        }
        return None;
    }

    // Auxiliary + participle / gerund.
    if w0.pos == PosTag::Auxiliary && start + 1 < words.len() {
        let aux = w0.token.lower.as_str();
        let w1 = &words[start + 1];
        if matches!(aux, "is" | "are" | "am") {
            if let Some((base, VerbInflection::Gerund)) = lemmatize_verb(&w1.token.lower) {
                return Some((start + 2, base, ClauseTense::PresentContinuous));
            }
        } else if matches!(aux, "was" | "were") {
            if let Some((base, VerbInflection::Gerund)) = lemmatize_verb(&w1.token.lower) {
                return Some((start + 2, base, ClauseTense::PastContinuous));
            }
        } else if matches!(aux, "has" | "have") {
            if let Some((base, infl)) = lemmatize_verb(&w1.token.lower) {
                if matches!(infl, VerbInflection::PastParticiple | VerbInflection::Past) {
                    return Some((start + 2, base, ClauseTense::PresentPerfect));
                }
            }
        } else if aux == "had" {
            if let Some((base, infl)) = lemmatize_verb(&w1.token.lower) {
                if matches!(infl, VerbInflection::PastParticiple | VerbInflection::Past) {
                    return Some((start + 2, base, ClauseTense::PastPerfect));
                }
            }
        }
        return None;
    }

    // Simple finite verb (present or past).
    if let Some((base, infl)) = lemmatize_verb(&w0.token.lower) {
        let tense = match infl {
            VerbInflection::Base | VerbInflection::ThirdPersonSingular => ClauseTense::SimplePresent,
            VerbInflection::Past => ClauseTense::SimplePast,
            _ => return None,
        };
        return Some((start + 1, base, tense));
    }

    None
}

fn format_promoted_subject(tokens: &[crate::linguistic::pos::TaggedToken]) -> String {
    if tokens.len() == 1 && tokens[0].pos == PosTag::Pronoun {
        return match tokens[0].token.lower.as_str() {
            "me" => "I".to_string(),
            "us" => "We".to_string(),
            "them" => "They".to_string(),
            "him" => "He".to_string(),
            "her" => "She".to_string(),
            "it" => "It".to_string(),
            "you" => "You".to_string(),
            other => capitalize_first(other),
        };
    }

    let mut parts: Vec<String> = tokens.iter().map(|t| t.token.text.clone()).collect();
    if let Some(first) = parts.first_mut() {
        if !is_sentinel(first) {
            *first = capitalize_first(first);
        }
    }
    parts.join(" ")
}

fn format_agent_phrase(tokens: &[crate::linguistic::pos::TaggedToken]) -> String {
    if tokens.len() == 1 && tokens[0].pos == PosTag::Pronoun {
        return match tokens[0].token.lower.as_str() {
            "i" => "me".to_string(),
            "we" => "us".to_string(),
            "they" => "them".to_string(),
            "he" => "him".to_string(),
            "she" => "her".to_string(),
            "it" => "it".to_string(),
            "you" => "you".to_string(),
            other => other.to_string(),
        };
    }

    let mut parts: Vec<String> = tokens.iter().map(|t| t.token.text.clone()).collect();
    if let Some(first) = parts.first_mut() {
        let should_lower = !is_sentinel(first)
            && !tokens[0].token.is_all_caps()
            && tokens[0].pos != PosTag::ProperNoun
            && matches!(
                tokens[0].pos,
                PosTag::Determiner | PosTag::Adjective | PosTag::Noun
            );
        if should_lower {
            *first = lowercase_first(first);
        }
    }
    parts.join(" ")
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => {
            let mut out = String::with_capacity(s.len());
            for up in c.to_uppercase() {
                out.push(up);
            }
            out.push_str(chars.as_str());
            out
        }
    }
}

fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => {
            let mut out = String::with_capacity(s.len());
            for lo in c.to_lowercase() {
                out.push(lo);
            }
            out.push_str(chars.as_str());
            out
        }
    }
}

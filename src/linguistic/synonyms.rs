use crate::linguistic::embeddings::EmbeddingProvider;
use crate::linguistic::match_case;
use crate::linguistic::morphology::{inflect_verb, is_plural_noun, lemmatize_verb, pluralize_noun};
use crate::linguistic::pos::{tag_sentence_tokens, PosTag};
use crate::linguistic::tokenizer::{detokenize, tokenize_lossless, TokenKind};
use crate::protection::is_sentinel;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynonymRegister {
    Academic,
    Plain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynonymReplacement {
    pub original: String,
    pub replacement: String,
    pub pos: PosTag,
    pub similarity: f64,
}

#[derive(Debug, Clone)]
struct SynonymEntry {
    lemma: &'static str,
    pos: PosTag,
    academic: &'static [&'static str],
    plain: &'static [&'static str],
}

/// Curated offline lexical synonym bank grouped by POS and register.
/// Carefully restricted to semantically tight, high-precision replacements that preserve meaning.
const SYNONYM_ENTRIES: &[SynonymEntry] = &[
    // Verbs
    SynonymEntry { lemma: "show", pos: PosTag::Verb, academic: &["demonstrate", "indicate", "illustrate"], plain: &["show", "reveal"] },
    SynonymEntry { lemma: "use", pos: PosTag::Verb, academic: &["employ", "apply"], plain: &["use"] },
    SynonymEntry { lemma: "utilize", pos: PosTag::Verb, academic: &["employ", "apply"], plain: &["use"] },
    SynonymEntry { lemma: "leverage", pos: PosTag::Verb, academic: &["use", "apply"], plain: &["use"] },
    SynonymEntry { lemma: "examine", pos: PosTag::Verb, academic: &["investigate", "evaluate", "assess"], plain: &["study", "check"] },
    SynonymEntry { lemma: "investigate", pos: PosTag::Verb, academic: &["examine", "analyze"], plain: &["study", "look into"] },
    SynonymEntry { lemma: "evaluate", pos: PosTag::Verb, academic: &["assess", "examine"], plain: &["review", "test"] },
    SynonymEntry { lemma: "improve", pos: PosTag::Verb, academic: &["enhance", "strengthen", "refine"], plain: &["improve", "boost"] },
    SynonymEntry { lemma: "enhance", pos: PosTag::Verb, academic: &["improve", "strengthen"], plain: &["improve"] },
    SynonymEntry { lemma: "reduce", pos: PosTag::Verb, academic: &["decrease", "lower", "mitigate"], plain: &["cut", "lower"] },
    SynonymEntry { lemma: "increase", pos: PosTag::Verb, academic: &["expand", "raise"], plain: &["grow", "raise"] },
    SynonymEntry { lemma: "create", pos: PosTag::Verb, academic: &["develop", "construct", "establish"], plain: &["build", "make"] },
    SynonymEntry { lemma: "develop", pos: PosTag::Verb, academic: &["construct", "formulate", "establish"], plain: &["build", "create"] },
    SynonymEntry { lemma: "find", pos: PosTag::Verb, academic: &["identify", "observe", "determine"], plain: &["find", "spot"] },
    SynonymEntry { lemma: "get", pos: PosTag::Verb, academic: &["obtain", "acquire"], plain: &["get"] },
    SynonymEntry { lemma: "obtain", pos: PosTag::Verb, academic: &["acquire", "collect"], plain: &["get"] },
    SynonymEntry { lemma: "help", pos: PosTag::Verb, academic: &["assist", "support"], plain: &["help"] },
    SynonymEntry { lemma: "facilitate", pos: PosTag::Verb, academic: &["support", "enable"], plain: &["help", "make easier"] },
    SynonymEntry { lemma: "explain", pos: PosTag::Verb, academic: &["clarify", "describe"], plain: &["explain"] },
    SynonymEntry { lemma: "suggest", pos: PosTag::Verb, academic: &["indicate", "propose"], plain: &["suggest"] },
    SynonymEntry { lemma: "confirm", pos: PosTag::Verb, academic: &["verify", "validate"], plain: &["confirm", "check"] },
    SynonymEntry { lemma: "change", pos: PosTag::Verb, academic: &["modify", "alter", "adjust"], plain: &["change"] },
    SynonymEntry { lemma: "commence", pos: PosTag::Verb, academic: &["initiate", "begin"], plain: &["start", "begin"] },
    SynonymEntry { lemma: "terminate", pos: PosTag::Verb, academic: &["conclude", "end"], plain: &["end", "stop"] },
    SynonymEntry { lemma: "endeavor", pos: PosTag::Verb, academic: &["attempt"], plain: &["try"] },
    SynonymEntry { lemma: "ascertain", pos: PosTag::Verb, academic: &["determine", "verify"], plain: &["find out", "check"] },

    // Nouns
    SynonymEntry { lemma: "method", pos: PosTag::Noun, academic: &["approach", "procedure", "technique"], plain: &["method", "way"] },
    SynonymEntry { lemma: "methodology", pos: PosTag::Noun, academic: &["approach", "method"], plain: &["method"] },
    SynonymEntry { lemma: "result", pos: PosTag::Noun, academic: &["outcome", "finding"], plain: &["result"] },
    SynonymEntry { lemma: "problem", pos: PosTag::Noun, academic: &["issue", "challenge", "difficulty"], plain: &["problem"] },
    SynonymEntry { lemma: "goal", pos: PosTag::Noun, academic: &["objective", "aim"], plain: &["goal"] },
    SynonymEntry { lemma: "objective", pos: PosTag::Noun, academic: &["aim", "purpose"], plain: &["goal"] },
    SynonymEntry { lemma: "benefit", pos: PosTag::Noun, academic: &["advantage"], plain: &["benefit"] },
    SynonymEntry { lemma: "effect", pos: PosTag::Noun, academic: &["impact", "influence"], plain: &["effect"] },
    SynonymEntry { lemma: "study", pos: PosTag::Noun, academic: &["investigation", "analysis"], plain: &["study"] },
    SynonymEntry { lemma: "change", pos: PosTag::Noun, academic: &["modification", "shift"], plain: &["change"] },
    SynonymEntry { lemma: "error", pos: PosTag::Noun, academic: &["inaccuracy", "discrepancy"], plain: &["mistake", "error"] },
    SynonymEntry { lemma: "evidence", pos: PosTag::Noun, academic: &["support", "documentation"], plain: &["proof", "evidence"] },

    // Adjectives
    SynonymEntry { lemma: "important", pos: PosTag::Adjective, academic: &["significant", "notable", "central"], plain: &["important", "key"] },
    SynonymEntry { lemma: "big", pos: PosTag::Adjective, academic: &["substantial", "large", "considerable"], plain: &["big", "large"] },
    SynonymEntry { lemma: "large", pos: PosTag::Adjective, academic: &["substantial", "considerable", "extensive"], plain: &["large", "big"] },
    SynonymEntry { lemma: "small", pos: PosTag::Adjective, academic: &["limited", "modest", "minor"], plain: &["small"] },
    SynonymEntry { lemma: "good", pos: PosTag::Adjective, academic: &["effective", "reliable", "favorable"], plain: &["good", "strong"] },
    SynonymEntry { lemma: "bad", pos: PosTag::Adjective, academic: &["unfavorable", "adverse", "poor"], plain: &["poor", "weak"] },
    SynonymEntry { lemma: "fast", pos: PosTag::Adjective, academic: &["rapid", "efficient"], plain: &["fast", "quick"] },
    SynonymEntry { lemma: "clear", pos: PosTag::Adjective, academic: &["evident", "distinct", "explicit"], plain: &["clear"] },
    SynonymEntry { lemma: "common", pos: PosTag::Adjective, academic: &["frequent", "prevalent", "widespread"], plain: &["common"] },
    SynonymEntry { lemma: "different", pos: PosTag::Adjective, academic: &["distinct", "varied"], plain: &["different"] },
    SynonymEntry { lemma: "difficult", pos: PosTag::Adjective, academic: &["challenging", "complex"], plain: &["hard", "difficult"] },
    SynonymEntry { lemma: "sufficient", pos: PosTag::Adjective, academic: &["adequate"], plain: &["enough"] },
    SynonymEntry { lemma: "numerous", pos: PosTag::Adjective, academic: &["multiple", "several"], plain: &["many"] },
    SynonymEntry { lemma: "paramount", pos: PosTag::Adjective, academic: &["essential", "primary"], plain: &["vital", "key"] },
    SynonymEntry { lemma: "pivotal", pos: PosTag::Adjective, academic: &["central", "important"], plain: &["key"] },
    SynonymEntry { lemma: "optimal", pos: PosTag::Adjective, academic: &["effective", "best"], plain: &["best"] },
    SynonymEntry { lemma: "utilitarian", pos: PosTag::Adjective, academic: &["practical"], plain: &["practical"] },

    // Adverbs
    SynonymEntry { lemma: "often", pos: PosTag::Adverb, academic: &["frequently", "commonly"], plain: &["often"] },
    SynonymEntry { lemma: "quickly", pos: PosTag::Adverb, academic: &["rapidly"], plain: &["quickly", "fast"] },
    SynonymEntry { lemma: "mostly", pos: PosTag::Adverb, academic: &["primarily", "largely"], plain: &["mostly"] },
    SynonymEntry { lemma: "usually", pos: PosTag::Adverb, academic: &["typically", "generally"], plain: &["usually"] },
    SynonymEntry { lemma: "clearly", pos: PosTag::Adverb, academic: &["evidently", "distinctly"], plain: &["clearly"] },
    SynonymEntry { lemma: "significantly", pos: PosTag::Adverb, academic: &["substantially", "markedly", "considerably"], plain: &["greatly", "strongly"] },
    SynonymEntry { lemma: "approximately", pos: PosTag::Adverb, academic: &["roughly"], plain: &["about"] },
    SynonymEntry { lemma: "subsequently", pos: PosTag::Adverb, academic: &["thereafter"], plain: &["later", "then"] },
    SynonymEntry { lemma: "prior", pos: PosTag::Adverb, academic: &["previously"], plain: &["before"] },
];

/// Fixed expressions / idioms whose component words must NOT be individually swapped.
const FIXED_EXPRESSIONS: &[&str] = &[
    "in order to",
    "as a result",
    "take into account",
    "play a role",
    "carry out",
    "state of the art",
    "null hypothesis",
    "confidence interval",
    "standard deviation",
    "statistically significant",
    "on the other hand",
    "at the same time",
    "in contrast",
    "for instance",
    "for example",
    "in particular",
    "in addition",
    "as well as",
    "due to",
    "according to",
    "with respect to",
    "in terms of",
    "best practices",
    "case study",
    "real world",
    "long term",
    "short term",
];

/// Perform context-aware, inflection-preserving, collocation-guarded synonym replacement
/// on a single sentence using `provider` to verify semantic confidence.
pub fn replace_synonyms_in_sentence<R: Rng>(
    sentence: &str,
    register: SynonymRegister,
    probability: f64,
    min_similarity: f64,
    protected_terms: &HashSet<String>,
    provider: &dyn EmbeddingProvider,
    rng: &mut R,
) -> (String, Vec<SynonymReplacement>) {
    if probability <= 0.0 {
        return (sentence.to_string(), Vec::new());
    }

    let mut tokens = tokenize_lossless(sentence);
    let tagged = tag_sentence_tokens(&tokens);
    let protected_ranges = find_fixed_expression_ranges(sentence);

    // Map token start offset -> PosTag.
    let mut pos_by_start = std::collections::HashMap::new();
    for tt in &tagged {
        pos_by_start.insert(tt.token.start, tt.pos);
    }

    let mut replacements = Vec::new();
    // Cap replacements per sentence to avoid unnatural thesaurus-stuffing.
    let max_per_sentence = 2usize;

    for (idx, tok) in tokens.iter_mut().enumerate() {
        if replacements.len() >= max_per_sentence {
            break;
        }
        if tok.kind != TokenKind::Word || is_sentinel(&tok.text) {
            continue;
        }
        if tok.is_all_caps() || protected_terms.contains(&tok.lower) {
            continue;
        }
        // Protect proper nouns (mid-sentence capitalized words).
        let pos = pos_by_start.get(&tok.start).copied().unwrap_or(PosTag::Unknown);
        if pos == PosTag::ProperNoun || (idx > 0 && tok.is_capitalized() && tok.lower != "i") {
            continue;
        }
        // Protect words inside fixed expressions.
        if protected_ranges
            .iter()
            .any(|&(s, e)| tok.start >= s && tok.end <= e)
        {
            continue;
        }

        // Only consider content words: Noun, Verb, Adjective, Adverb.
        if !matches!(
            pos,
            PosTag::Noun | PosTag::Verb | PosTag::Adjective | PosTag::Adverb
        ) {
            continue;
        }

        let Some((candidate_raw, similarity)) = select_best_synonym(
            &tok.lower,
            pos,
            register,
            min_similarity,
            sentence,
            provider,
        ) else {
            continue;
        };

        if candidate_raw.eq_ignore_ascii_case(&tok.lower) {
            continue;
        }

        if rng.gen::<f64>() <= probability {
            let cased = match_case(&tok.text, &candidate_raw);
            replacements.push(SynonymReplacement {
                original: tok.text.clone(),
                replacement: cased.clone(),
                pos,
                similarity,
            });
            tok.text = cased;
            tok.lower = tok.text.to_lowercase();
        }
    }

    (detokenize(&tokens), replacements)
}

fn select_best_synonym(
    word_lower: &str,
    pos: PosTag,
    register: SynonymRegister,
    min_similarity: f64,
    sentence_context: &str,
    provider: &dyn EmbeddingProvider,
) -> Option<(String, f64)> {
    // Handle verb lemmatization + inflection preservation.
    let (lookup_lemma, verb_infl, plural_noun) = match pos {
        PosTag::Verb => {
            if let Some((base, infl)) = lemmatize_verb(word_lower) {
                (base, Some(infl), false)
            } else {
                (word_lower.to_string(), None, false)
            }
        }
        PosTag::Noun => {
            if is_plural_noun(word_lower) && word_lower.ends_with('s') {
                let singular = word_lower.trim_end_matches('s').to_string();
                (singular, None, true)
            } else {
                (word_lower.to_string(), None, false)
            }
        }
        _ => (word_lower.to_string(), None, false),
    };

    let entry = SYNONYM_ENTRIES
        .iter()
        .find(|e| e.pos == pos && e.lemma == lookup_lemma)?;

    let candidates = match register {
        SynonymRegister::Academic => entry.academic,
        SynonymRegister::Plain => entry.plain,
    };

    let mut best: Option<(String, f64)> = None;
    for &cand in candidates {
        if cand == lookup_lemma {
            continue;
        }
        let inflected = if let Some(infl) = verb_infl {
            inflect_verb(cand, infl)
        } else if plural_noun {
            pluralize_noun(cand)
        } else {
            cand.to_string()
        };

        // Score both word-level semantic similarity and sentence-level semantic consistency.
        let word_sim = provider.similarity(word_lower, &inflected).unwrap_or(0.0);
        let candidate_sentence = sentence_context.replacen(word_lower, &inflected, 1);
        let sent_sim = provider
            .similarity(sentence_context, &candidate_sentence)
            .unwrap_or(0.0);
        let combined = 0.5 * word_sim + 0.5 * sent_sim;

        if combined >= min_similarity {
            if best.as_ref().map(|b| combined > b.1).unwrap_or(true) {
                best = Some((inflected, combined));
            }
        }
    }

    best
}

fn find_fixed_expression_ranges(sentence: &str) -> Vec<(usize, usize)> {
    let lower = sentence.to_ascii_lowercase();
    let mut ranges = Vec::new();
    for &expr in FIXED_EXPRESSIONS {
        let mut from = 0usize;
        while let Some(rel) = lower[from..].find(expr) {
            let start = from + rel;
            let end = start + expr.len();
            ranges.push((start, end));
            from = end;
        }
    }
    ranges
}

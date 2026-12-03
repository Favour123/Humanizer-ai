use crate::linguistic::morphology::{lemmatize_verb, INTRANSITIVE_VERBS, REGULAR_TRANSITIVE_VERBS};
use crate::linguistic::tokenizer::{Token, TokenKind};
use serde::{Deserialize, Serialize};

/// Coarse part-of-speech tag produced by the built-in lexicon + morphological tagger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PosTag {
    Noun,
    ProperNoun,
    Verb,
    Auxiliary,
    Modal,
    Adjective,
    Adverb,
    Pronoun,
    Determiner,
    Preposition,
    Conjunction,
    Number,
    Punctuation,
    Sentinel,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaggedToken {
    pub token: Token,
    pub pos: PosTag,
    pub confidence: f32,
}

const DETERMINERS: &[&str] = &[
    "a", "an", "the", "this", "that", "these", "those", "my", "your", "his", "her", "its", "our",
    "their", "each", "every", "some", "any", "no", "several", "many", "few", "both", "all",
    "another", "such",
];

const PRONOUNS: &[&str] = &[
    "i", "me", "you", "he", "him", "she", "her", "it", "we", "us", "they", "them", "who", "whom",
    "whose", "which", "myself", "yourself", "himself", "herself", "itself", "ourselves",
    "themselves", "someone", "anyone", "everyone", "nobody", "something", "anything", "everything",
];

const AUXILIARIES: &[&str] = &[
    "am", "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does",
    "did",
];

const MODALS: &[&str] = &[
    "can", "could", "will", "would", "shall", "should", "may", "might", "must",
];

const PREPOSITIONS: &[&str] = &[
    "in", "on", "at", "by", "for", "with", "about", "against", "between", "into", "through",
    "during", "before", "after", "above", "below", "to", "from", "up", "down", "of", "off", "over",
    "under", "within", "without", "across", "among", "around", "behind", "beside", "beyond",
    "near", "toward", "towards", "upon", "via", "per", "despite", "throughout",
];

const CONJUNCTIONS: &[&str] = &[
    "and", "but", "or", "nor", "yet", "so", "because", "although", "though", "while", "whereas",
    "if", "unless", "until", "since", "when", "whenever", "whether", "however", "moreover",
    "furthermore", "therefore", "consequently", "nevertheless", "nonetheless",
];

const COMMON_ADVERBS: &[&str] = &[
    "not", "never", "always", "often", "sometimes", "rarely", "seldom", "already", "still",
    "just", "only", "also", "even", "very", "quite", "rather", "too", "almost", "nearly",
    "simply", "merely", "essentially", "basically", "actually", "really", "truly", "clearly",
    "significantly", "substantially", "dramatically", "effectively", "efficiently", "rapidly",
    "quickly", "slowly", "carefully", "strongly", "widely", "commonly", "frequently", "typically",
    "generally", "usually", "mostly", "largely", "primarily", "mainly", "especially",
    "particularly", "specifically", "notably", "remarkably", "exceptionally", "extremely",
    "highly", "deeply", "greatly", "heavily", "increasingly", "ultimately", "finally",
    "initially", "currently", "recently", "previously", "subsequently", "consequently",
    "additionally", "furthermore", "moreover", "however", "therefore", "hence", "thus",
    "instead", "otherwise", "meanwhile", "nonetheless", "nevertheless", "similarly",
];

const COMMON_ADJECTIVES: &[&str] = &[
    "good", "bad", "big", "small", "large", "short", "long", "high", "low", "new", "old", "young",
    "great", "important", "significant", "substantial", "major", "minor", "key", "critical",
    "crucial", "essential", "vital", "primary", "secondary", "main", "central", "core", "clear",
    "simple", "complex", "complicated", "difficult", "easy", "hard", "strong", "weak", "fast",
    "slow", "quick", "rapid", "effective", "efficient", "reliable", "robust", "accurate",
    "precise", "valid", "consistent", "relevant", "appropriate", "suitable", "useful", "valuable",
    "beneficial", "positive", "negative", "neutral", "direct", "indirect", "active", "passive",
    "formal", "informal", "academic", "professional", "technical", "scientific", "empirical",
    "theoretical", "practical", "experimental", "statistical", "quantitative", "qualitative",
    "comprehensive", "extensive", "thorough", "detailed", "specific", "general", "broad",
    "narrow", "common", "rare", "frequent", "typical", "usual", "normal", "standard", "modern",
    "traditional", "current", "recent", "previous", "prior", "initial", "final", "overall",
    "total", "full", "complete", "partial", "local", "global", "national", "public", "private",
    "natural", "human", "digital", "manual", "automated", "original", "existing", "available",
    "possible", "likely", "unlikely", "certain", "obvious", "evident", "apparent", "different",
    "similar", "various", "diverse", "multiple", "several", "unique", "distinct", "separate",
    "innovative", "novel", "seamless", "pivotal", "paramount", "transformative", "optimal",
    "adept", "proficient", "numerous", "myriad", "plethora",
];

/// Tag a sequence of non-whitespace tokens in a sentence.
pub fn tag_sentence_tokens(tokens: &[Token]) -> Vec<TaggedToken> {
    let words_only: Vec<Token> = tokens
        .iter()
        .filter(|t| t.kind != TokenKind::Whitespace)
        .cloned()
        .collect();

    let mut result: Vec<TaggedToken> = Vec::with_capacity(words_only.len());

    for (idx, tok) in words_only.iter().enumerate() {
        let prev_pos = result.last().map(|t| t.pos);
        let (pos, confidence) = classify_token(tok, idx == 0, prev_pos);
        result.push(TaggedToken {
            token: tok.clone(),
            pos,
            confidence,
        });
    }

    result
}

fn classify_token(tok: &Token, is_sentence_start: bool, prev_pos: Option<PosTag>) -> (PosTag, f32) {
    match tok.kind {
        TokenKind::Sentinel => return (PosTag::Sentinel, 1.0),
        TokenKind::Number => return (PosTag::Number, 1.0),
        TokenKind::Punctuation => return (PosTag::Punctuation, 1.0),
        TokenKind::Whitespace => return (PosTag::Unknown, 0.0),
        TokenKind::Word => {}
    }

    let w = tok.lower.as_str();

    if MODALS.contains(&w) {
        return (PosTag::Modal, 0.98);
    }
    if AUXILIARIES.contains(&w) {
        return (PosTag::Auxiliary, 0.96);
    }
    if DETERMINERS.contains(&w) {
        return (PosTag::Determiner, 0.95);
    }
    if PRONOUNS.contains(&w) {
        return (PosTag::Pronoun, 0.95);
    }
    if PREPOSITIONS.contains(&w) {
        return (PosTag::Preposition, 0.92);
    }
    if CONJUNCTIONS.contains(&w) {
        return (PosTag::Conjunction, 0.92);
    }
    if COMMON_ADVERBS.contains(&w) {
        return (PosTag::Adverb, 0.90);
    }

    // Mid-sentence capitalized word is very likely a proper noun (unless all-caps or sentence start).
    if !is_sentence_start && tok.is_capitalized() && w != "i" {
        return (PosTag::ProperNoun, 0.85);
    }

    if COMMON_ADJECTIVES.contains(&w) {
        return (PosTag::Adjective, 0.88);
    }

    // Disambiguate noun vs verb using preceding context (determiner/preposition favors noun/adj;
    // pronoun/modal/auxiliary favors verb).
    let after_det_or_prep = matches!(
        prev_pos,
        Some(PosTag::Determiner | PosTag::Preposition | PosTag::Adjective)
    );
    let after_subj_or_modal = matches!(
        prev_pos,
        Some(PosTag::Pronoun | PosTag::Modal | PosTag::Auxiliary | PosTag::Adverb)
    );

    if !after_det_or_prep && lemmatize_verb(w).is_some() {
        let conf = if after_subj_or_modal { 0.90 } else { 0.80 };
        return (PosTag::Verb, conf);
    }

    // Morphological suffix heuristics.
    if w.ends_with("ly") && w.len() > 4 && !matches!(w, "only" | "early" | "family" | "supply" | "reply" | "apply") {
        return (PosTag::Adverb, 0.82);
    }

    if w.ends_with("tion")
        || w.ends_with("sion")
        || w.ends_with("ment")
        || w.ends_with("ness")
        || w.ends_with("ity")
        || w.ends_with("ance")
        || w.ends_with("ence")
        || w.ends_with("ship")
        || w.ends_with("ism")
        || w.ends_with("ist")
    {
        return (PosTag::Noun, 0.84);
    }

    if w.ends_with("ous")
        || w.ends_with("ful")
        || w.ends_with("less")
        || w.ends_with("able")
        || w.ends_with("ible")
        || w.ends_with("ive")
        || w.ends_with("al")
        || w.ends_with("ic")
    {
        return (PosTag::Adjective, 0.75);
    }

    if !after_det_or_prep && (REGULAR_TRANSITIVE_VERBS.contains(&w) || INTRANSITIVE_VERBS.contains(&w)) {
        return (PosTag::Verb, 0.78);
    }

    if w.ends_with("ize") || w.ends_with("ise") || w.ends_with("ify") || w.ends_with("ate") {
        if after_det_or_prep {
            return (PosTag::Noun, 0.60);
        }
        return (PosTag::Verb, 0.70);
    }

    // Default open-class fallback: Noun after determiner/preposition/adjective, otherwise low-confidence Noun.
    (PosTag::Noun, if after_det_or_prep { 0.78 } else { 0.55 })
}

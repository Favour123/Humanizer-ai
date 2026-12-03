pub mod passive;
pub mod transitions;

use crate::academic::passive::{try_convert_to_passive, PassiveConversion};
use crate::academic::transitions::{insert_academic_transitions, TransitionInsertion};
use crate::config::HumanizerConfig;
use crate::linguistic::contractions::{expand_contractions, ContractionEdit};
use crate::linguistic::embeddings::{EmbeddingProvider, LexicalSimilarityProvider};
use crate::linguistic::sentences::{split_paragraph_sentences, split_paragraphs};
use crate::linguistic::synonyms::{
    replace_synonyms_in_sentence, SynonymRegister, SynonymReplacement,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicTransformReport {
    pub text: String,
    pub contractions_expanded: Vec<ContractionEdit>,
    pub transitions_inserted: Vec<TransitionInsertion>,
    pub passive_conversions: Vec<PassiveConversion>,
    pub synonym_replacements: Vec<SynonymReplacement>,
}

/// Rust-native AcademicTextHumanizer engine operating on pre-masked text.
///
/// Prioritizes grammatical accuracy and semantic fidelity over random variation:
/// - Contraction expansion with possessive protection and `'s` / `'d` disambiguation.
/// - Logically-gated academic transitions (never consecutive or duplicated per paragraph).
/// - Conservative, optional active-to-passive conversion preserving tense & agreement.
/// - Context-guarded, inflection-preserving synonym selection via an `EmbeddingProvider`.
pub struct AcademicHumanizer<'a> {
    config: &'a HumanizerConfig,
    embeddings: &'a dyn EmbeddingProvider,
}

impl<'a> AcademicHumanizer<'a> {
    pub fn new(config: &'a HumanizerConfig, embeddings: &'a dyn EmbeddingProvider) -> Self {
        Self { config, embeddings }
    }

    pub fn transform(&self, masked_text: &str) -> AcademicTransformReport {
        let mut rng = ChaCha8Rng::seed_from_u64(self.config.general.seed);
        let mut contractions_expanded = Vec::new();
        let mut transitions_inserted = Vec::new();
        let mut passive_conversions = Vec::new();
        let mut synonym_replacements = Vec::new();

        // Step 1: Contraction expansion (when configured).
        let after_contractions = if self.config.academic.expand_contractions {
            let res = expand_contractions(masked_text);
            contractions_expanded = res.edits;
            res.text
        } else {
            masked_text.to_string()
        };

        let protected_terms: HashSet<String> = self
            .config
            .general
            .protected_terms
            .iter()
            .map(|t| t.to_ascii_lowercase())
            .collect();

        // Process paragraph-by-paragraph to preserve Markdown structure and blank lines.
        let paragraphs = split_paragraphs(&after_contractions);
        let mut rebuilt_paragraphs = Vec::with_capacity(paragraphs.len());

        for para in paragraphs {
            let trimmed = para.trim();
            // Do not transform Markdown headings, lists, blockquotes, or fenced code sentinels.
            if trimmed.starts_with('#')
                || trimmed.starts_with("- ")
                || trimmed.starts_with("* ")
                || trimmed.starts_with("> ")
                || trimmed.starts_with("⟪HPROT_")
            {
                rebuilt_paragraphs.push(para.to_string());
                continue;
            }

            let mut sents = split_paragraph_sentences(para);

            // Step 2: Optional conservative passive voice conversion.
            if self.config.academic.use_passive_voice
                && self.config.transformations.passive_voice_probability > 0.0
            {
                for s in &mut sents {
                    if let Some(conv) = try_convert_to_passive(s) {
                        if rng.gen::<f64>() <= self.config.transformations.passive_voice_probability
                        {
                            *s = conv.converted.clone();
                            passive_conversions.push(conv);
                        }
                    }
                }
            }

            // Step 3: Optional context-guarded synonym selection.
            if self.config.academic.replace_synonyms
                && self.config.transformations.synonym_replacement_probability > 0.0
            {
                for s in &mut sents {
                    let (updated, reps) = replace_synonyms_in_sentence(
                        s,
                        SynonymRegister::Academic,
                        self.config.transformations.synonym_replacement_probability,
                        self.config.transformations.min_synonym_similarity,
                        &protected_terms,
                        self.embeddings,
                        &mut rng,
                    );
                    *s = updated;
                    synonym_replacements.extend(reps);
                }
            }

            // Step 4: Optional logically justified academic transitions.
            if self.config.academic.add_transitions
                && self.config.transformations.academic_transition_probability > 0.0
            {
                let (with_trans, ins) = insert_academic_transitions(
                    &sents,
                    self.config.transformations.academic_transition_probability,
                    &mut rng,
                );
                sents = with_trans;
                transitions_inserted.extend(ins);
            }

            rebuilt_paragraphs.push(sents.join(" "));
        }

        let final_text = if rebuilt_paragraphs.is_empty() {
            after_contractions
        } else {
            rebuilt_paragraphs.join("\n\n")
        };

        AcademicTransformReport {
            text: final_text,
            contractions_expanded,
            transitions_inserted,
            passive_conversions,
            synonym_replacements,
        }
    }
}

/// Convenience helper using the default offline lexical similarity provider.
pub fn transform_academic(masked_text: &str, config: &HumanizerConfig) -> AcademicTransformReport {
    let provider = LexicalSimilarityProvider::new();
    AcademicHumanizer::new(config, &provider).transform(masked_text)
}

use crate::errors::{HumanizerError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;

/// The 13 supported writing contexts for context-aware humanization and analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WritingContext {
    Academic,
    Professional,
    Conversational,
    Business,
    Email,
    JobApplication,
    Linkedin,
    Blog,
    TechnicalDocs,
    Research,
    SocialMedia,
    Creative,
    General,
}

impl WritingContext {
    /// Return all 13 writing contexts in canonical order.
    pub const ALL: [WritingContext; 13] = [
        WritingContext::Academic,
        WritingContext::Professional,
        WritingContext::Conversational,
        WritingContext::Business,
        WritingContext::Email,
        WritingContext::JobApplication,
        WritingContext::Linkedin,
        WritingContext::Blog,
        WritingContext::TechnicalDocs,
        WritingContext::Research,
        WritingContext::SocialMedia,
        WritingContext::Creative,
        WritingContext::General,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            WritingContext::Academic => "academic",
            WritingContext::Professional => "professional",
            WritingContext::Conversational => "conversational",
            WritingContext::Business => "business",
            WritingContext::Email => "email",
            WritingContext::JobApplication => "job_application",
            WritingContext::Linkedin => "linkedin",
            WritingContext::Blog => "blog",
            WritingContext::TechnicalDocs => "technical_docs",
            WritingContext::Research => "research",
            WritingContext::SocialMedia => "social_media",
            WritingContext::Creative => "creative",
            WritingContext::General => "general",
        }
    }

    /// Return the default behavioral profile for a given writing context.
    pub fn default_profile(&self) -> ContextProfile {
        match self {
            WritingContext::Academic | WritingContext::Research => ContextProfile {
                expand_contractions: Some(true),
                allow_contractions: Some(false),
                simplify_complex_phrases: Some(true),
                allow_first_person: Some(false),
                prefer_active_voice: Some(false),
                preserve_domain_precision: Some(true),
                target_avg_sentence_len: Some((15.0, 28.0)),
                max_em_dashes_per_100_words: Some(0.15),
            },
            WritingContext::TechnicalDocs => ContextProfile {
                expand_contractions: Some(false),
                allow_contractions: Some(true),
                simplify_complex_phrases: Some(true),
                allow_first_person: Some(false),
                prefer_active_voice: Some(true),
                preserve_domain_precision: Some(true),
                target_avg_sentence_len: Some((10.0, 20.0)),
                max_em_dashes_per_100_words: Some(0.5),
            },
            WritingContext::Professional
            | WritingContext::Business
            | WritingContext::JobApplication => ContextProfile {
                expand_contractions: Some(false),
                allow_contractions: Some(true),
                simplify_complex_phrases: Some(true),
                allow_first_person: Some(true),
                prefer_active_voice: Some(true),
                preserve_domain_precision: Some(true),
                target_avg_sentence_len: Some((12.0, 22.0)),
                max_em_dashes_per_100_words: Some(1.0),
            },
            WritingContext::Email | WritingContext::Linkedin => ContextProfile {
                expand_contractions: Some(false),
                allow_contractions: Some(true),
                simplify_complex_phrases: Some(true),
                allow_first_person: Some(true),
                prefer_active_voice: Some(true),
                preserve_domain_precision: Some(false),
                target_avg_sentence_len: Some((9.0, 18.0)),
                max_em_dashes_per_100_words: Some(1.0),
            },
            WritingContext::Blog | WritingContext::General => ContextProfile {
                expand_contractions: Some(false),
                allow_contractions: Some(true),
                simplify_complex_phrases: Some(true),
                allow_first_person: Some(true),
                prefer_active_voice: Some(true),
                preserve_domain_precision: Some(false),
                target_avg_sentence_len: Some((11.0, 20.0)),
                max_em_dashes_per_100_words: Some(1.5),
            },
            WritingContext::Conversational
            | WritingContext::SocialMedia
            | WritingContext::Creative => ContextProfile {
                expand_contractions: Some(false),
                allow_contractions: Some(true),
                simplify_complex_phrases: Some(true),
                allow_first_person: Some(true),
                prefer_active_voice: Some(true),
                preserve_domain_precision: Some(false),
                target_avg_sentence_len: Some((8.0, 18.0)),
                max_em_dashes_per_100_words: Some(2.0),
            },
        }
    }
}

impl fmt::Display for WritingContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WritingContext {
    type Err = HumanizerError;

    fn from_str(s: &str) -> Result<Self> {
        let normalized = s.trim().to_ascii_lowercase().replace('-', "_");
        match normalized.as_str() {
            "academic" => Ok(WritingContext::Academic),
            "professional" => Ok(WritingContext::Professional),
            "conversational" => Ok(WritingContext::Conversational),
            "business" => Ok(WritingContext::Business),
            "email" => Ok(WritingContext::Email),
            "job_application" | "cover_letter" | "job" => Ok(WritingContext::JobApplication),
            "linkedin" => Ok(WritingContext::Linkedin),
            "blog" | "article" => Ok(WritingContext::Blog),
            "technical_docs" | "technical" | "docs" => Ok(WritingContext::TechnicalDocs),
            "research" => Ok(WritingContext::Research),
            "social_media" | "social" => Ok(WritingContext::SocialMedia),
            "creative" => Ok(WritingContext::Creative),
            "general" | "everyday" => Ok(WritingContext::General),
            other => Err(HumanizerError::UnknownContext(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub language: String,
    pub preserve_meaning: bool,
    pub preserve_technical_terms: bool,
    pub preserve_citations: bool,
    pub preserve_quotes: bool,
    pub preserve_formatting: bool,
    pub seed: u64,
    pub protected_terms: Vec<String>,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            preserve_meaning: true,
            preserve_technical_terms: true,
            preserve_citations: true,
            preserve_quotes: true,
            preserve_formatting: true,
            seed: 42,
            protected_terms: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AcademicConfig {
    pub expand_contractions: bool,
    pub add_transitions: bool,
    pub use_passive_voice: bool,
    pub replace_synonyms: bool,
}

impl Default for AcademicConfig {
    fn default() -> Self {
        Self {
            expand_contractions: true,
            add_transitions: false,
            use_passive_voice: false,
            replace_synonyms: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TransformationsConfig {
    pub passive_voice_probability: f64,
    pub synonym_replacement_probability: f64,
    pub academic_transition_probability: f64,
    pub simplify_complex_phrases: bool,
    pub min_synonym_similarity: f64,
}

impl Default for TransformationsConfig {
    fn default() -> Self {
        Self {
            passive_voice_probability: 0.20,
            synonym_replacement_probability: 0.30,
            academic_transition_probability: 0.30,
            simplify_complex_phrases: true,
            min_synonym_similarity: 0.55,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct QualityConfig {
    pub check_readability: bool,
    pub check_repetition: bool,
    pub check_semantic_consistency: bool,
    pub check_grammar: bool,
}

impl Default for QualityConfig {
    fn default() -> Self {
        Self {
            check_readability: true,
            check_repetition: true,
            check_semantic_consistency: true,
            check_grammar: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleConfig {
    pub avoid_unnecessary_em_dashes: bool,
    pub avoid_forced_triads: bool,
    pub avoid_generic_introductions: bool,
    pub avoid_repetitive_conclusions: bool,
    pub avoid_chatbot_framing: bool,
    pub avoid_excessive_bold: bool,
}

impl Default for StyleConfig {
    fn default() -> Self {
        Self {
            avoid_unnecessary_em_dashes: true,
            avoid_forced_triads: true,
            avoid_generic_introductions: true,
            avoid_repetitive_conclusions: true,
            avoid_chatbot_framing: true,
            avoid_excessive_bold: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ContextProfile {
    pub expand_contractions: Option<bool>,
    pub allow_contractions: Option<bool>,
    pub simplify_complex_phrases: Option<bool>,
    pub allow_first_person: Option<bool>,
    pub prefer_active_voice: Option<bool>,
    pub preserve_domain_precision: Option<bool>,
    pub target_avg_sentence_len: Option<(f64, f64)>,
    pub max_em_dashes_per_100_words: Option<f64>,
}

impl ContextProfile {
    /// Merge user overrides on top of a base profile.
    pub fn merged_with(&self, override_profile: &ContextProfile) -> ContextProfile {
        ContextProfile {
            expand_contractions: override_profile
                .expand_contractions
                .or(self.expand_contractions),
            allow_contractions: override_profile
                .allow_contractions
                .or(self.allow_contractions),
            simplify_complex_phrases: override_profile
                .simplify_complex_phrases
                .or(self.simplify_complex_phrases),
            allow_first_person: override_profile
                .allow_first_person
                .or(self.allow_first_person),
            prefer_active_voice: override_profile
                .prefer_active_voice
                .or(self.prefer_active_voice),
            preserve_domain_precision: override_profile
                .preserve_domain_precision
                .or(self.preserve_domain_precision),
            target_avg_sentence_len: override_profile
                .target_avg_sentence_len
                .or(self.target_avg_sentence_len),
            max_em_dashes_per_100_words: override_profile
                .max_em_dashes_per_100_words
                .or(self.max_em_dashes_per_100_words),
        }
    }
}

/// Complete Humanizer configuration loaded from TOML and merged with CLI overrides.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HumanizerConfig {
    pub general: GeneralConfig,
    pub academic: AcademicConfig,
    pub transformations: TransformationsConfig,
    pub quality: QualityConfig,
    pub style: StyleConfig,
    pub contexts: BTreeMap<String, ContextProfile>,
}

impl HumanizerConfig {
    /// Load configuration from a TOML file and validate it.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = path.as_ref();
        let raw = fs::read_to_string(path_ref).map_err(|source| HumanizerError::IoPath {
            path: path_ref.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&raw, path_ref)
    }

    /// Parse configuration from a TOML string and validate it.
    pub fn from_toml_str(raw: &str, source_path: &Path) -> Result<Self> {
        let cfg: Self = toml::from_str(raw).map_err(|e| HumanizerError::ConfigParse {
            path: source_path.to_path_buf(),
            message: e.to_string(),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Load from an explicit path, or discover `humanizer.toml` in the current directory,
    /// falling back cleanly to defaults if no file is present.
    pub fn load_or_default(explicit_path: Option<&Path>) -> Result<Self> {
        if let Some(p) = explicit_path {
            return Self::load_from_path(p);
        }
        let default_path = Path::new("humanizer.toml");
        if default_path.exists() {
            Self::load_from_path(default_path)
        } else {
            Ok(Self::default())
        }
    }

    /// Resolve effective profile for a specific writing context.
    pub fn effective_profile(&self, context: WritingContext) -> ContextProfile {
        let base = context.default_profile();
        if let Some(override_profile) = self.contexts.get(context.as_str()) {
            base.merged_with(override_profile)
        } else {
            base
        }
    }

    /// Validate probability ranges, language codes, and context keys.
    pub fn validate(&self) -> Result<()> {
        if self.general.language.trim().is_empty() {
            return Err(HumanizerError::ConfigValidation(
                "general.language must not be empty".to_string(),
            ));
        }

        let probs = [
            (
                "transformations.passive_voice_probability",
                self.transformations.passive_voice_probability,
            ),
            (
                "transformations.synonym_replacement_probability",
                self.transformations.synonym_replacement_probability,
            ),
            (
                "transformations.academic_transition_probability",
                self.transformations.academic_transition_probability,
            ),
            (
                "transformations.min_synonym_similarity",
                self.transformations.min_synonym_similarity,
            ),
        ];

        for (name, val) in probs {
            if !(0.0..=1.0).contains(&val) || val.is_nan() {
                return Err(HumanizerError::ConfigValidation(format!(
                    "{name} must be between 0.0 and 1.0 (got {val})"
                )));
            }
        }

        for key in self.contexts.keys() {
            WritingContext::from_str(key).map_err(|_| {
                HumanizerError::ConfigValidation(format!(
                    "Unknown context key 'contexts.{key}' in configuration"
                ))
            })?;
        }

        Ok(())
    }

    /// Serialize default configuration to nicely formatted TOML.
    pub fn default_toml_template() -> String {
        include_str!("../../humanizer.toml").to_string()
    }
}

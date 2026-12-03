# Configuration Reference (`humanizer.toml`)

Humanizer automatically discovers `./humanizer.toml` in the current directory, accepts an explicit `--config <FILE>`, and falls back to safe defaults if no file is present.

Generate a starter configuration file anytime with:
```bash
humanizer config init
```

## Full Schema

```toml
[general]
language = "en"
preserve_meaning = true
preserve_technical_terms = true
preserve_citations = true
preserve_quotes = true
preserve_formatting = true
seed = 42
protected_terms = ["Zero-Knowledge Proof", "HNSW"]

[academic]
expand_contractions = true
add_transitions = false
use_passive_voice = false
replace_synonyms = false

[transformations]
passive_voice_probability = 0.20
synonym_replacement_probability = 0.30
academic_transition_probability = 0.30
simplify_complex_phrases = true
min_synonym_similarity = 0.55

[quality]
check_readability = true
check_repetition = true
check_semantic_consistency = true
check_grammar = true

[style]
avoid_unnecessary_em_dashes = true
avoid_forced_triads = true
avoid_generic_introductions = true
avoid_repetitive_conclusions = true
avoid_chatbot_framing = true
avoid_excessive_bold = true
```

## Context-Specific Overrides

Any of the 13 writing contexts (`academic`, `professional`, `conversational`, `business`, `email`, `job_application`, `linkedin`, `blog`, `technical_docs`, `research`, `social_media`, `creative`, `general`) can be customized under `[contexts.<name>]`:

```toml
[contexts.academic]
expand_contractions = true
allow_contractions = false
simplify_complex_phrases = true
allow_first_person = false
prefer_active_voice = false
preserve_domain_precision = true
target_avg_sentence_len = [15.0, 26.0]
max_em_dashes_per_100_words = 0.5
```

## Validation Rules

`humanizer config validate` enforces:
- `general.language` must be non-empty.
- All probabilities (`passive_voice_probability`, `synonym_replacement_probability`, `academic_transition_probability`, `min_synonym_similarity`) must be finite numbers in `[0.0, 1.0]`.
- Every `[contexts.<key>]` table must match one of the 13 valid writing contexts.

## Precedence Order

1. Built-in context defaults
2. `humanizer.toml` global sections (`[general]`, `[academic]`, `[transformations]`, `[style]`)
3. `humanizer.toml` `[contexts.<name>]` overrides
4. Explicit CLI flags (`--seed`, `--add-transitions`, `--use-passive-voice`, `--replace-synonyms`, `--style`, etc.)

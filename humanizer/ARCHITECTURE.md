# Architecture

Humanizer separates **contextual AI judgment** (the Agent Skill layer) from **deterministic text processing and invariant enforcement** (the Rust Engine).

```text
                       ┌────────────────────────────────────┐
                       │      Compatible AI Assistant        │
                       │ (Claude, Cursor, Gemini, AGY, etc.) │
                       └───────────────┬────────────────────┘
                                       │ loads on demand
                                       ▼
                       ┌────────────────────────────────────┐
                       │   Agent Skill Layer (SKILL.md)      │
                       │   skills/humanizer/ + references/   │
                       └───────────────┬────────────────────┘
                                       │ optional local CLI invocation
                                       ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                            Rust Engine (humanizer)                           │
│                                                                              │
│  Input ─▶ Unicode NFC ─▶ Semantic Masker (⟪HPROT_N⟫)                         │
│                               │                                              │
│          ┌────────────────────┼────────────────────┐                         │
│          ▼                    ▼                    ▼                         │
│    Analyzer Layer       Transform Pipelines   Evaluator Layer                │
│  - AI Pattern Rules   - Phrase Simplifier     - Clarity / Readability        │
│  - Readability        - AcademicHumanizer     - Repetition / Variety         │
│  - Repetition         - Professional Rules    - Transition / Structure       │
│  - Sentence Rhythm    - Conversational Rules  - Semantic Guard Check         │
│                               │                                              │
│                               ▼                                              │
│                     Span Unmasker + Invariant Guard                          │
│                     (auto-rollback if any span lost)                         │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Module Separation

| Module | Responsibility |
| :--- | :--- |
| `src/errors/` | Strongly-typed `HumanizerError` enum via `thiserror`. |
| `src/config/` | `HumanizerConfig`, 13 `WritingContext` profiles, TOML loading, strict validation. |
| `src/protection/` | Span masking (`⟪HPROT_N⟫`), restoration, and independent post-edit semantic invariant checks. |
| `src/linguistic/` | Unicode NFC normalization, abbreviation-aware sentence splitting, lossless tokenization, irregular verb morphology (110+ verbs), lexicon/suffix POS tagger, context-aware contraction expander, replaceable `EmbeddingProvider` trait, and collocation-guarded synonym selector. |
| `src/analyzer/` | Read-only diagnostic analysis: 16 configurable pattern categories, Flesch/FK/Coleman-Liau readability, repetition, and sentence-length variation. |
| `src/academic/` | Rust-native `AcademicHumanizer`: contraction expansion, logically-gated academic transitions, conservative passive voice conversion, and seeded synonym replacement. |
| `src/professional/` | Direct workplace clarity rules for business, email, cover letters, and LinkedIn. |
| `src/conversational/` | Natural cadence rules and optional safe contractions for conversational, blog, social, and creative writing. |
| `src/humanizer/` | Context-aware orchestrator combining masking, simplification, context pipelines, style hygiene, unmasking, invariant verification, and Rayon batch execution. |
| `src/evaluator/` | Multi-dimensional writing-characteristic report (explicitly non-authorship). |
| `src/cli/` | `clap` CLI subcommands, stdin/file/batch/recursive I/O, and overwrite protection. |

## Honest NLP & Parsing Design Boundaries

Unlike Python stacks that bundle multi-hundred-megabyte neural dependency parsers (`spaCy`) and PyTorch sentence transformers, this Rust engine is designed to run **offline, fast, and dependency-light with zero Python runtime**:

1. **Syntactic Analysis & Passive Voice**: Full neural dependency parsing is not faked with brittle regexes. Instead, `src/academic/passive.rs` implements a conservative, lexicon-backed SVO clause parser that **only** converts high-confidence simple active transitive clauses and skips complex multi-clause, ambiguous, copular, or intransitive sentences.
2. **Semantic Similarity**: `src/linguistic/embeddings.rs` defines a clean `EmbeddingProvider` trait. The default `LexicalSimilarityProvider` runs completely offline in pure Rust (semantic-field clusters + hashed n-gram vectors + Jaro-Winkler). Users who want transformer embeddings can plug in an ONNX Runtime (`ort`) implementation behind the optional `onnx` feature without rewriting any engine logic.
3. **AI-Assisted Contextual Rewriting**: Deep discourse reorganization, subtle tone adaptation, and nuanced domain editing remain the responsibility of the AI assistant guided by `skills/humanizer/SKILL.md`.

## Safety Invariants

- **Never silently overwrite user files**: `--output` and `--in-place` fail with `HumanizerError::RefuseOverwrite` unless `--force` is explicitly provided.
- **Never corrupt factual spans**: If sentinel unmasking or post-transform `verify_semantic_preservation` detects any missing number, date, citation, URL, code span, quote, or protected technical term while `preserve_meaning = true`, the engine rolls back to the original text and reports the reason.
- **Deterministic testing**: All probabilistic academic selections draw from `ChaCha8Rng::seed_from_u64(config.general.seed)`.

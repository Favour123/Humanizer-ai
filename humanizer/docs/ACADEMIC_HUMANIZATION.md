# Academic Humanization Architecture

The `humanizer::academic` module reimagines the Python `AcademicTextHumanizer` concept (`spaCy`, `Sentence Transformers`, `WordNet`) in idiomatic, zero-Python Rust while prioritizing **grammatical accuracy and semantic preservation** over blind stochastic paraphrasing.

## Design Differences from the Python Prototype

| Capability | Python Prototype | Rust `humanizer::academic` Design |
| :--- | :--- | :--- |
| Runtime | Python + spaCy + PyTorch (~1–2 GB) | Single native Rust binary, zero Python, zero API keys |
| Contractions | Simple regex lookup | Case-preserving expander with curly apostrophes, possessive protection (`John's research`), and context-aware `'s` (`is`/`has`) & `'d` (`would`/`had`) disambiguation |
| Academic Transitions | Random insertion by probability | **Logical-relation gated** (`Addition`, `CauseEffect`, `Contrast`, `Comparison`, `Illustration`), never consecutive, never duplicated in a paragraph |
| Passive Voice | spaCy dependency parse | Conservative lexicon-backed SVO clause parser covering 110+ irregular verbs and 250+ transitive verbs; skips intransitive, copular, and ambiguous multi-clause sentences |
| Synonyms | WordNet + Sentence Transformers | POS- and inflection-preserving curated lexical bank with fixed-expression/proper-noun/technical-term guards + replaceable `EmbeddingProvider` similarity gate |
| Reproducibility | Unseeded or global random | Per-run `ChaCha8Rng::seed_from_u64(config.general.seed)` |

## Supported Capabilities & Guarantees

### 1. Contraction Expansion (`src/linguistic/contractions.rs`)
- Expands unambiguous contractions (`can't` → `cannot`, `won't` → `will not`, `they're` → `they are`, `we've` → `we have`, `I'll` → `I will`).
- Preserves capitalization (`Can't` → `Cannot`, `DON'T` → `DO NOT`, `I'll` → `I will`).
- Disambiguates `'s` (`it's been` → `it has been` vs. `it's clear` → `it is clear`) and `'d` (`I'd completed` → `I had completed` vs. `I'd prefer` → `I would prefer`).
- Preserves possessives (`John's research`, `the authors' dataset`, `the system's latency`).

### 2. Logically-Gated Academic Transitions (`src/academic/transitions.rs`)
Supports all 15 academic transitions:
- Addition: *Moreover*, *Furthermore*, *Additionally*, *In addition*
- Cause/Effect: *Therefore*, *Consequently*, *Hence*, *As a result*
- Contrast: *However*, *Nevertheless*, *Nonetheless*, *In contrast*
- Comparison: *Similarly*
- Illustration: *For instance*, *In particular*

Transitions are inserted **only** when discourse cues between adjacent sentences support the relation, never on the first sentence of a paragraph, and never on consecutive sentences.

### 3. Conservative Passive Voice (`src/academic/passive.rs`)
Optional (`academic.use_passive_voice = false` by default). Converts clean simple active transitive clauses while preserving tense (simple present/past, continuous, perfect, modal), subject/object number agreement (`was`/`were`, `is`/`are`, `has been`/`have been`), pronoun case, and irregular past participles (`wrote` → `was written`, `chose` → `were chosen`).

**Documented Limitation:** Because Rust has no lightweight built-in neural dependency parser, sentences with subordinate clauses, relative pronouns (`that`, `which`, `who`), coordinating conjunctions, quotations, or intransitive/copular verbs are intentionally skipped rather than risking ungrammatical output.

### 4. Context-Guarded Synonym Selection (`src/linguistic/synonyms.rs`)
Optional (`academic.replace_synonyms = false` by default). Preserves POS, verb tense/inflection, noun pluralization, fixed expressions (`in order to`, `null hypothesis`, `as a result`), proper nouns, and technical terms, accepting a candidate only when similarity meets `transformations.min_synonym_similarity`.

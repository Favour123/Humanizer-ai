# Rust Engine Reference

The `humanizer` crate can be used both as a standalone CLI binary and as a Rust library (`humanizer`).

## Library Usage Example

```rust
use humanizer::analyzer::analyze_text;
use humanizer::config::{HumanizerConfig, WritingContext};
use humanizer::evaluator::evaluate_text;
use humanizer::humanizer::humanize_text;

fn main() -> humanizer::Result<()> {
    let cfg = HumanizerConfig::default();
    let input = "Utilization of the aforementioned methodology facilitates the implementation of an effective operational framework.";

    let analysis = analyze_text(input, WritingContext::General, &cfg);
    println!("Detected {} patterns", analysis.patterns.len());

    let outcome = humanize_text(input, WritingContext::General, &cfg)?;
    println!("Output: {}", outcome.output);

    let quality = evaluate_text(&outcome.output, Some(input), WritingContext::General, &cfg);
    println!("Overall writing characteristics: {:.1}/100", quality.overall_writing_quality);
    Ok(())
}
```

## Semantic Protection Layer (`humanizer::protection`)

Before any transformation runs, `mask_protected()` replaces sensitive spans with unique Unicode sentinels (`⟪HPROT_0⟫`, `⟪HPROT_1⟫`, ...):

1. Fenced code blocks (` ``` ` / `~~~`) and inline code (`` `...` ``)
2. Display math (`$$...$$`) and inline LaTeX math (`$...$`)
3. URLs and email addresses
4. Academic citations (`(Smith et al., 2024)`, `[1, 2]`, `[@key]`, `\cite{...}`)
5. Direct quotations (`"..."`, `“...”`)
6. Dates, numbers, percentages, currency amounts, p-values, sample sizes
7. Built-in technical/scientific/legal terminology, CamelCase/snake_case identifiers, and user-configured `general.protected_terms`

After transformation, `unmask_protected()` restores every span verbatim, and `verify_semantic_preservation()` independently re-extracts factual invariants from both original and transformed texts. If any invariant fails while `preserve_meaning = true`, `humanize_text()` rolls back safely to the original input.

## Embedding Provider Abstraction (`humanizer::linguistic::embeddings`)

```rust
pub trait EmbeddingProvider: Send + Sync {
    fn name(&self) -> &str;
    fn embed(&self, text: &str) -> Result<Vec<f32>>;
    fn similarity(&self, a: &str, b: &str) -> Result<f64>;
}
```

- **Default (`LexicalSimilarityProvider`)**: Pure-Rust offline semantic-field + character n-gram + Jaro-Winkler similarity provider. Fast, deterministic, zero external runtime dependencies.
- **Optional ONNX Adapter (`OnnxEmbeddingProvider`)**: Replaceable adapter point for users who wish to supply local ONNX sentence-transformer weights without rewriting downstream callers.

## Parallel Batch Processing

`humanize_batch_files()` uses `rayon` to process collections of files concurrently while maintaining deterministic per-file RNG seeds and strict semantic checks.

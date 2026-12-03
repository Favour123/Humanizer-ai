use humanizer::config::{HumanizerConfig, WritingContext};
use humanizer::humanizer::humanize_text;
use humanizer::protection::{mask_protected, unmask_protected, verify_semantic_preservation};
use proptest::prelude::*;

#[test]
fn preserves_citations_numbers_urls_code_math_quotes_and_technical_terms() {
    let mut cfg = HumanizerConfig::default();
    cfg.general
        .protected_terms
        .push("Zero-Knowledge Proof".to_string());
    cfg.academic.expand_contractions = true;
    cfg.academic.replace_synonyms = true;
    cfg.transformations.synonym_replacement_probability = 0.9;

    let input = r#"# Experimental Evaluation

In order to evaluate the Zero-Knowledge Proof pipeline (Smith et al., 2024; Lee & Park, 2023) [1, 2], we tested `verify_proof()` on 2026-03-15.
The system reduced latency by 42.5% ($p < 0.05$, n = 120) and saved $1,250.50 per run.
As the authors noted, "We don't alter quoted statements even in formal mode."
Reference implementation: https://example.org/zkp-bench and contact dev@example.org.

```rust
fn main() {
    // Utilization of aforementioned comments inside code must stay untouched.
    println!("can't touch this");
}
```
"#;

    let outcome = humanize_text(input, WritingContext::Academic, &cfg).expect("humanize succeeds");
    assert!(outcome.semantic_check.passed, "violations: {:?}", outcome.semantic_check.violations);
    assert!(!outcome.rolled_back_for_safety);

    // Verify every critical entity survived verbatim.
    for expected in [
        "Zero-Knowledge Proof",
        "(Smith et al., 2024; Lee & Park, 2023)",
        "[1, 2]",
        "`verify_proof()`",
        "2026-03-15",
        "42.5%",
        "$p < 0.05$",
        "n = 120",
        "$1,250.50",
        "\"We don't alter quoted statements even in formal mode.\"",
        "https://example.org/zkp-bench",
        "dev@example.org",
        "// Utilization of aforementioned comments inside code must stay untouched.",
        "println!(\"can't touch this\");",
    ] {
        assert!(
            outcome.output.contains(expected),
            "Expected protected entity `{expected}` in output:\n{}",
            outcome.output
        );
    }
}

#[test]
fn preserves_unicode_names_diacritics_and_markdown_headings() {
    let cfg = HumanizerConfig::default();
    let input = "## Résumé for José Müller\n\nUtilization of PostgreSQL helped José Müller cut query latency by 18% in Zürich.";
    let outcome = humanize_text(input, WritingContext::Professional, &cfg).expect("humanize succeeds");

    assert!(outcome.output.contains("## Résumé for José Müller"));
    assert!(outcome.output.contains("José Müller"));
    assert!(outcome.output.contains("PostgreSQL"));
    assert!(outcome.output.contains("18%"));
    assert!(outcome.output.contains("Zürich"));
    assert!(outcome.output.contains("Using PostgreSQL"));
}

#[test]
fn semantic_verification_detects_missing_citation_or_number() {
    let cfg = HumanizerConfig::default();
    let original = "According to (Smith, 2024), accuracy reached 94.2% at https://example.com.";
    let corrupted = "According to recent work, accuracy reached high levels.";

    let report = verify_semantic_preservation(original, corrupted, &cfg);
    assert!(!report.passed);
    assert!(report.violations.len() >= 3);
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        rng_seed: proptest::test_runner::RngSeed::Fixed(42),
        failure_persistence: None,
        .. ProptestConfig::default()
    })]

    #[test]
    fn mask_unmask_roundtrip_is_lossless(
        prefix in "[A-Za-z ,]{0,40}",
        num in 1u32..99999u32,
        suffix in "[A-Za-z .]{0,40}"
    ) {
        let cfg = HumanizerConfig::default();
        let text = format!("{prefix} value={num}% `code_{num}` https://example.org/{num} {suffix}");
        let masked = mask_protected(&text, &cfg);
        let restored = unmask_protected(&masked.text, &masked.spans).unwrap();
        prop_assert_eq!(restored, text);
    }
}

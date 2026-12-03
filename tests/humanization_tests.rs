use humanizer::config::{HumanizerConfig, WritingContext};
use humanizer::humanizer::humanize_text;

#[test]
fn simplifies_prompt_reference_example_accurately() {
    let cfg = HumanizerConfig::default();
    let before = "Utilization of the aforementioned methodology facilitates the implementation of an effective operational framework.";
    let outcome = humanize_text(before, WritingContext::General, &cfg).unwrap();

    assert_eq!(
        outcome.output,
        "Using this method helps establish an effective way of working."
    );
}

#[test]
fn preserves_already_natural_human_prose() {
    let cfg = HumanizerConfig::default();
    let natural = "We tested the release candidate overnight on three Linux nodes. Memory usage stayed flat at 410 MB, so we are ready to tag v1.2 tomorrow morning.";
    let outcome = humanize_text(natural, WritingContext::Professional, &cfg).unwrap();

    assert!(!outcome.changed);
    assert_eq!(outcome.output, natural);
}

#[test]
fn professional_mode_cleans_corporate_fluff_while_keeping_clarity() {
    let cfg = HumanizerConfig::default();
    let input = "Please be advised that we should circle back at your earliest convenience in order to leverage our existing budget.";
    let outcome = humanize_text(input, WritingContext::Email, &cfg).unwrap();

    assert!(!outcome.output.to_ascii_lowercase().contains("please be advised"));
    assert!(outcome.output.contains("follow up"));
    assert!(outcome.output.contains("when you have a chance"));
    assert!(outcome.output.contains("use our existing budget"));
}

#[test]
fn conversational_mode_softens_stiff_transitions_and_adds_natural_contractions() {
    let cfg = HumanizerConfig::default();
    let input = "Furthermore, it is not difficult to see why users do not like slow forms. Nevertheless, we have fixed the main bottleneck.";
    let outcome = humanize_text(input, WritingContext::Conversational, &cfg).unwrap();

    assert!(outcome.output.starts_with("Also,"));
    assert!(outcome.output.contains("Still,"));
    assert!(outcome.output.contains("don't"));
    assert!(outcome.output.contains("we've"));
}

#[test]
fn all_13_writing_contexts_execute_cleanly() {
    let cfg = HumanizerConfig::default();
    let sample = "In order to measure performance, the team tested 3 models on 2026-05-01.";

    for ctx in WritingContext::ALL {
        let outcome = humanize_text(sample, ctx, &cfg)
            .unwrap_or_else(|e| panic!("Context {ctx} failed: {e}"));
        assert!(outcome.semantic_check.passed, "Semantic check failed for {ctx}");
        assert!(outcome.output.contains("3"));
        assert!(outcome.output.contains("2026-05-01"));
    }
}

#[test]
fn simplifies_subtle_abstract_filler_phrases() {
    let cfg = HumanizerConfig::default();
    let input = "When it comes to caching, Redis plays a crucial role in serving a wide range of requests.";
    let outcome = humanize_text(input, WritingContext::Professional, &cfg).unwrap();

    assert!(outcome.output.contains("For caching"));
    assert!(outcome.output.contains("Redis shapes"));
    assert!(outcome.output.contains("many requests"));
}

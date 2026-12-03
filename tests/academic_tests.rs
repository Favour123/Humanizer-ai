use humanizer::academic::passive::try_convert_to_passive;
use humanizer::academic::transitions::{infer_discourse_relation, insert_academic_transitions, DiscourseRelation};
use humanizer::academic::transform_academic;
use humanizer::config::HumanizerConfig;
use humanizer::linguistic::contractions::expand_contractions;
use humanizer::linguistic::embeddings::LexicalSimilarityProvider;
use humanizer::linguistic::synonyms::{replace_synonyms_in_sentence, SynonymRegister};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::HashSet;

#[test]
fn contraction_expansion_handles_standard_cases_and_capitalization() {
    let input = "Can't we see they're ready? We've confirmed it won't fail, and I'll check what isn't done. DON'T stop.";
    let res = expand_contractions(input);

    assert!(res.text.contains("Cannot we see they are ready?"));
    assert!(res.text.contains("We have confirmed it will not fail"));
    assert!(res.text.contains("I will check what is not done."));
    assert!(res.text.contains("DO NOT stop."));
    assert!(res.edits.len() >= 6);
}

#[test]
fn contraction_expansion_handles_curly_apostrophes_and_preserves_possessives() {
    let input = "John’s research confirms the system's latency isn’t higher, and the authors' dataset doesn't drift.";
    let res = expand_contractions(input);

    assert!(res.text.contains("John’s research"));
    assert!(res.text.contains("system's latency"));
    assert!(res.text.contains("authors' dataset"));
    assert!(res.text.contains("is not higher"));
    assert!(res.text.contains("does not drift"));
}

#[test]
fn ambiguous_contractions_disambiguate_s_and_d_by_context() {
    let input = "It's been proven that it's reliable. I'd completed the review before I'd recommend changes.";
    let res = expand_contractions(input);

    assert!(
        res.text.contains("It has been proven"),
        "Expected 'It has been', got: {}",
        res.text
    );
    assert!(
        res.text.contains("that it is reliable"),
        "Expected 'it is reliable', got: {}",
        res.text
    );
    assert!(
        res.text.contains("I had completed"),
        "Expected 'I had completed', got: {}",
        res.text
    );
    assert!(
        res.text.contains("before I would recommend"),
        "Expected 'I would recommend', got: {}",
        res.text
    );
}

#[test]
fn academic_transitions_only_insert_when_logical_and_never_consecutively() {
    assert_eq!(
        infer_discourse_relation(
            "The model improved accuracy across five benchmarks.",
            "The approach remains difficult to deploy on small devices."
        ),
        Some(DiscourseRelation::Contrast)
    );
    assert_eq!(
        infer_discourse_relation(
            "We reduced batch latency by caching tokenized prompts.",
            "This leads to faster response times across production workloads."
        ),
        Some(DiscourseRelation::CauseEffect)
    );

    let sents = vec![
        "The model improved accuracy across five benchmarks.".to_string(),
        "The approach remains difficult to deploy on small devices.".to_string(),
        "This leads to higher energy consumption in edge deployments.".to_string(),
        "In our sample, older hardware showed the sharpest drop.".to_string(),
    ];

    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let (rewritten, insertions) = insert_academic_transitions(&sents, 1.0, &mut rng);

    assert!(!insertions.is_empty());
    // Verify no two consecutive sentences both received inserted transitions.
    for win in insertions.windows(2) {
        assert!(
            win[1].sentence_index > win[0].sentence_index + 1,
            "Transitions must not be inserted on consecutive sentences: {insertions:?}"
        );
    }
    // Verify first sentence was not prefixed.
    assert_eq!(rewritten[0], sents[0]);
}

#[test]
fn passive_voice_converts_regular_and_irregular_transitive_clauses() {
    let c1 = try_convert_to_passive("The researchers conducted the experiment.")
        .expect("should convert regular simple past");
    assert_eq!(c1.converted, "The experiment was conducted by the researchers.");

    let c2 = try_convert_to_passive("The team wrote the final report.")
        .expect("should convert irregular past verb 'wrote'");
    assert_eq!(c2.converted, "The final report was written by the team.");

    let c3 = try_convert_to_passive("The committee chose the candidates.")
        .expect("should preserve plural agreement for irregular verb 'chose'");
    assert_eq!(c3.converted, "The candidates were chosen by the committee.");

    let c4 = try_convert_to_passive("The authors have verified the results.")
        .expect("should convert present perfect");
    assert_eq!(c4.converted, "The results have been verified by the authors.");

    let c5 = try_convert_to_passive("The engineers will test the protocol.")
        .expect("should convert modal clause");
    assert_eq!(c5.converted, "The protocol will be tested by the engineers.");
}

#[test]
fn passive_voice_rejects_intransitive_copular_and_complex_sentences() {
    assert!(try_convert_to_passive("The temperature rose rapidly.").is_none());
    assert!(try_convert_to_passive("The model is accurate.").is_none());
    assert!(try_convert_to_passive("There are several limitations.").is_none());
    assert!(try_convert_to_passive("The experiment was conducted by the team.").is_none());
    assert!(try_convert_to_passive("Did the researchers conduct the experiment?").is_none());
    assert!(
        try_convert_to_passive("The researchers conducted the experiment, and they published results.")
            .is_none()
    );
}

#[test]
fn synonym_replacement_preserves_inflection_fixed_expressions_and_protected_terms() {
    let provider = LexicalSimilarityProvider::new();
    let mut protected = HashSet::new();
    protected.insert("method".to_string());

    let sentence = "In order to show important results, the team examined the method in Paris.";
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let (rewritten, reps) = replace_synonyms_in_sentence(
        sentence,
        SynonymRegister::Academic,
        1.0,
        0.45,
        &protected,
        &provider,
        &mut rng,
    );

    // Fixed expression "In order to", protected term "method", and proper noun "Paris" must remain untouched.
    assert!(rewritten.starts_with("In order to "));
    assert!(rewritten.contains("method"));
    assert!(rewritten.contains("Paris"));
    assert!(!reps.is_empty());
}

#[test]
fn academic_engine_is_reproducible_with_same_seed() {
    let mut cfg = HumanizerConfig::default();
    cfg.general.seed = 12345;
    cfg.academic.expand_contractions = true;
    cfg.academic.add_transitions = true;
    cfg.academic.use_passive_voice = true;
    cfg.academic.replace_synonyms = true;
    cfg.transformations.passive_voice_probability = 0.8;
    cfg.transformations.synonym_replacement_probability = 0.8;
    cfg.transformations.academic_transition_probability = 0.8;

    let text = "The researchers conducted the experiment. It's clear they didn't ignore anomalies. The approach remains difficult to scale across older clusters.";

    let run1 = transform_academic(text, &cfg);
    let run2 = transform_academic(text, &cfg);
    assert_eq!(run1.text, run2.text);
}

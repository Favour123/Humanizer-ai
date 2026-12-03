use humanizer::analyzer::ai_patterns::PatternCategory;
use humanizer::analyzer::analyze_text;
use humanizer::config::{HumanizerConfig, WritingContext};

#[test]
fn detects_robotic_ai_patterns_and_repetition() {
    let cfg = HumanizerConfig::default();
    let sample = "\
Certainly! Here is your article:

In today's fast-paced world, it is important to note that teams must unlock your full potential. \
It's not just about speed; it's about clarity, precision, and excellence. \
Moreover, the platform offers reliability, scalability, and flexibility. \
Furthermore, the platform uses cutting-edge workflows — truly remarkable tools — to pave the way for growth — every single day. \
In conclusion, only time will tell.

I hope this helps!";

    let report = analyze_text(sample, WritingContext::Blog, &cfg);
    let categories: Vec<PatternCategory> = report.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::ChatbotFraming));
    assert!(categories.contains(&PatternCategory::GenericIntroduction));
    assert!(categories.contains(&PatternCategory::FormulaicContrast));
    assert!(categories.contains(&PatternCategory::ForcedTriad));
    assert!(categories.contains(&PatternCategory::GenericMotivational));
    assert!(categories.contains(&PatternCategory::ExcessiveTransitions));
    assert!(categories.contains(&PatternCategory::RepetitiveConclusion));
    assert!(categories.contains(&PatternCategory::ExcessiveEmDashes));
    assert!(!report.suggestions.is_empty());
}

#[test]
fn detects_repeated_sentence_openings_and_duplicate_sentences() {
    let cfg = HumanizerConfig::default();
    let sample = "\
The system processes requests quickly. \
The system validates payloads cleanly. \
The system logs errors reliably. \
The system processes requests quickly.";

    let report = analyze_text(sample, WritingContext::TechnicalDocs, &cfg);
    assert!(
        report
            .repetition
            .repeated_openings
            .iter()
            .any(|r| r.phrase == "the system" && r.count == 4),
        "Expected repeated 'the system' opening, got: {:?}",
        report.repetition.repeated_openings
    );
    assert_eq!(report.repetition.duplicate_sentences.len(), 1);
    assert!(report.repetition.repetition_index > 0.3);
}

#[test]
fn computes_readability_and_sentence_variety_metrics() {
    let cfg = HumanizerConfig::default();
    let natural = "We shipped the parser update on Tuesday. Latency dropped from 42 ms to 19 ms across three regions, which gave the checkout service breathing room during peak traffic. Next week we will audit cache eviction.";

    let report = analyze_text(natural, WritingContext::Professional, &cfg);
    assert_eq!(report.readability.sentence_count, 3);
    assert!(report.readability.word_count >= 30);
    assert!(report.readability.flesch_reading_ease > 40.0);
    assert!(report.sentence_structure.variation_coefficient > 0.25);
    assert!(!report.sentence_structure.monotonous_rhythm);
}

#[test]
fn style_flags_disable_corresponding_pattern_checks() {
    let mut cfg = HumanizerConfig::default();
    cfg.style.avoid_generic_introductions = false;
    cfg.style.avoid_chatbot_framing = false;

    let sample = "Certainly! In today's fast-paced world, teams build software.";
    let report = analyze_text(sample, WritingContext::General, &cfg);

    assert!(
        !report
            .patterns
            .iter()
            .any(|p| p.category == PatternCategory::GenericIntroduction
                || p.category == PatternCategory::ChatbotFraming)
    );
}

#[test]
fn detects_participle_tailing_paragraph_wrap_ups_and_uniform_streaks() {
    let cfg = HumanizerConfig::default();
    let sample = "\
The team redesigned the deployment pipeline, ensuring smoother weekly releases across services. \
Engineers also automated rollback checks, highlighting the value of repeatable testing steps. \
This ensures that production incidents stay rare during peak customer traffic windows. \
By doing so, reliability plays a crucial role in keeping teams confident today.";

    let report = analyze_text(sample, WritingContext::Professional, &cfg);
    let categories: Vec<PatternCategory> = report.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::ParticipleTailing));
    assert!(categories.contains(&PatternCategory::ParagraphWrapUp));
    assert!(report.sentence_structure.max_uniform_streak >= 4);
    assert!(report.sentence_structure.monotonous_rhythm);
}

#[test]
fn detects_clean_llm_academic_discourse_patterns_without_flagging_empirical_reporting() {
    let cfg = HumanizerConfig::default();

    let clean_llm_academic = "\
The model suits this study for two reasons. First, constraints seldom sit at a single level. \
Second, facilitators can be examined alongside barriers. A caution is needed, however. \
This matters here because insufficient activity is far from rare in the population. \
None of this evidence comes from local clinics, and none of it asks whether barriers differ by sex.";

    let flagged = analyze_text(clean_llm_academic, WritingContext::Academic, &cfg);
    let categories: Vec<PatternCategory> = flagged.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::EnumeratedSignposting));
    assert!(categories.contains(&PatternCategory::AphoristicEditorialTone));
    assert!(categories.contains(&PatternCategory::SelfReferentialMetaNarration));

    // Direct, matter-of-fact empirical synthesis (like unflagged Turnitin blocks) should remain clean.
    let empirical = "\
In a nationwide survey sampling 3,782 adults across six geopolitical zones between 2017 and 2018, \
Odili et al. (2020) reported an age-standardised hypertension prevalence of 38.1%, ranging from \
20.9% in the North-Central zone to 52.8% in the South-East zone. Prevalence was comparable between \
urban (39.2%) and rural (37.5%) residents, indicating a narrower geographic gap than earlier regional studies found.";

    let clean_report = analyze_text(empirical, WritingContext::Academic, &cfg);
    assert!(
        clean_report.patterns.is_empty(),
        "Direct empirical reporting should not trigger discourse flags, got: {:?}",
        clean_report.patterns
    );
    assert!(clean_report.readability.mattr_100 > 0.0 && clean_report.readability.mattr_100 <= 1.0);
}

#[test]
fn detects_layer2_clean_llm_syntactic_reflexes() {
    let cfg = HumanizerConfig::default();

    let layer2_sample = "\
Activity refers to bodily movement, and some surveys record walking, trading and chores. \
Self-report introduces recall error, a limitation that prior work acknowledged, and a national survey reported higher rates. \
Gender refers to social norms, expectations and opportunities, and these influence access to care, which suggests that roles shape outcomes. \
Age is treated as a covariate. Exposure is expected to shape participation, and both factors can add stress.";

    let report = analyze_text(layer2_sample, WritingContext::Academic, &cfg);
    let categories: Vec<PatternCategory> = report.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::CompoundAndStitching));
    assert!(categories.contains(&PatternCategory::EditorialAppositiveOrTail));
    assert!(categories.contains(&PatternCategory::TextbookDefinitionTemplate));
    assert!(categories.contains(&PatternCategory::ForcedTriad));
}

#[test]
fn detects_glossy_policy_register_and_framing_openers() {
    let cfg = HumanizerConfig::default();

    let glossy = "\
Hypertension remains one of the primary modifiable drivers of cardiovascular morbidity, placing a heavy clinical and economic burden on low-income countries. \
Despite clear clinical guidance, inactivity has risen steadily. \
Pooling 507 surveys across 163 countries, researchers estimated rising prevalence. \
Across regions, disparities persisted among women and older adults. \
These disparities do not stem from individual preference alone. \
Understanding how norms operate is necessary to design interventions that work beyond hospital walls. \
Semi-urban towns present a distinct context for examining these dynamics. \
Without local evidence, uniform lifestyle prescriptions fail to produce equitable outcomes.";

    let report = analyze_text(glossy, WritingContext::Academic, &cfg);
    let categories: Vec<PatternCategory> = report.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::GlossyPolicyRegister));
    assert!(categories.contains(&PatternCategory::FramingParticipleOpeners));
}

#[test]
fn flags_overpacked_very_long_sentences_and_low_function_word_density() {
    let cfg = HumanizerConfig::default();

    let dense = "\
Cardiovascular epidemiological surveillance documenting metropolitan hypertensive morbidity across heterogeneous socioeconomic cohorts demonstrates persistent pharmacological non-adherence alongside escalating institutional hospitalisation expenditures, while contemporaneous regional outpatient registries record substantial untreated systolic elevations exceeding international clinical thresholds (Patel et al., 2022). \
Longitudinal community-based behavioural assessments evaluating recreational aerobic participation among employed municipal residents identify compounding environmental obstacles including commercial gymnasium membership charges, congested arterial roadways, inadequate pedestrian lighting, and restrictive domestic scheduling expectations (Grant et al., 2023). \
Comparative cross-sectional institutional audits evaluating municipal clinic interventions reveal persistent infrastructural bottlenecks affecting diagnostic screening reliability across peripheral healthcare facilities (Okeke et al., 2021). \
Regional demographic analyses examining occupational sedentariness document progressive metabolic deterioration among commercial transport personnel across expanding semi-urban corridors (Mensah et al., 2024).";

    let report = analyze_text(dense, WritingContext::Academic, &cfg);
    assert!(
        report.sentence_structure.very_long_sentences >= 2,
        "Expected >=2 very long sentences, got {}",
        report.sentence_structure.very_long_sentences
    );
    assert!(
        report.readability.function_word_ratio < 0.35,
        "Expected low function word ratio, got {}",
        report.readability.function_word_ratio
    );
    assert!(
        report.readability.long_word_ratio >= 0.30,
        "Expected high long word ratio, got {}",
        report.readability.long_word_ratio
    );
    assert!(
        report.suggestions.iter().any(|s| s.contains("35+ words")),
        "Expected 35+ words suggestion, got: {:?}",
        report.suggestions
    );
    assert!(
        report
            .suggestions
            .iter()
            .any(|s| s.contains("Low function-word ratio")),
        "Expected low function-word ratio suggestion, got: {:?}",
        report.suggestions
    );
}

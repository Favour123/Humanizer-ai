use crate::config::{HumanizerConfig, WritingContext};
use crate::linguistic::morphology::is_past_participle;
use crate::linguistic::sentences::{count_words, split_paragraphs, split_sentences};
use crate::linguistic::tokenizer::word_tokens;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// Categories of writing patterns evaluated by the configurable rule engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatternCategory {
    GenericIntroduction,
    ChatbotFraming,
    RepetitiveConclusion,
    FormulaicContrast,
    ForcedTriad,
    ArtificiallySophisticatedVocabulary,
    UnnecessaryModifiers,
    ExcessiveTransitions,
    ExcessivePassiveVoice,
    GenericMotivational,
    InflatedDescription,
    ExcessiveEmDashes,
    UnnecessaryBoldFormatting,
    ObviousExplanation,
    RepetitiveSentenceOpening,
    RepeatedParagraphStructure,
    ParticipleTailing,
    ParagraphWrapUp,
    EnumeratedSignposting,
    AphoristicEditorialTone,
    SelfReferentialMetaNarration,
    CompoundAndStitching,
    EditorialAppositiveOrTail,
    TextbookDefinitionTemplate,
    GlossyPolicyRegister,
    FramingParticipleOpeners,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternFinding {
    pub category: PatternCategory,
    pub severity: Severity,
    pub matched_text: String,
    pub message: String,
    pub suggestion: String,
}

struct PhraseRule {
    category: PatternCategory,
    severity: Severity,
    pattern: &'static str,
    message: &'static str,
    suggestion: &'static str,
}

const PHRASE_RULES: &[PhraseRule] = &[
    PhraseRule {
        category: PatternCategory::GenericIntroduction,
        severity: Severity::Medium,
        pattern: r"(?i)\b(in today's fast-paced world|in the ever-evolving landscape|in today's digital age|in an era where|in the modern world of|as we navigate the complexities of|it is important to note that|it is worth noting that|in this comprehensive guide)\b",
        message: "Generic throat-clearing opening phrase detected.",
        suggestion: "Start directly with your concrete claim, context, or main point.",
    },
    PhraseRule {
        category: PatternCategory::ChatbotFraming,
        severity: Severity::High,
        pattern: r"(?i)(^\s*(certainly!|sure!|of course!|here is a |here's a |absolutely!|great question!)|\b(i hope this helps|let me know if you need anything else|feel free to ask if you have any questions|happy to help further)\b)",
        message: "Conversational assistant greeting or closing left in prose.",
        suggestion: "Remove assistant framing so the document stands on its own.",
    },
    PhraseRule {
        category: PatternCategory::RepetitiveConclusion,
        severity: Severity::Medium,
        pattern: r"(?i)\b(in conclusion,|to sum up,|in summary,|ultimately, by embracing|only time will tell|the future looks bright|moving forward, it is clear that)\b",
        message: "Formulaic concluding transition or wrap-up phrase.",
        suggestion: "Close with a specific takeaway, implication, or next step instead of a stock summary opener.",
    },
    PhraseRule {
        category: PatternCategory::FormulaicContrast,
        severity: Severity::Medium,
        pattern: r"(?i)\b(it(?:'s| is) not (?:just|merely|simply) (?:about )?[^.!?;]{3,60}[;,\-—]\s*it(?:'s| is) (?:also )?(?:about )?|not only [^.!?;]{3,60}, but also|more than just [^.!?;]{3,50}[—\-:]\s*it(?:'s| is))\b",
        message: "Formulaic 'not just X, it's Y' rhetorical contrast.",
        suggestion: "State the core point directly without relying on a canned contrast template.",
    },
    PhraseRule {
        category: PatternCategory::GenericMotivational,
        severity: Severity::Medium,
        pattern: r"(?i)\b(unlock (?:your|its|the) full potential|embark on a journey|take it to the next level|pave the way for|game[- ]changer|bridge the gap between|stand the test of time)\b",
        message: "Generic motivational cliché.",
        suggestion: "Replace with concrete outcomes or specific actions.",
    },
    PhraseRule {
        category: PatternCategory::InflatedDescription,
        severity: Severity::Low,
        pattern: r"(?i)\b(delve into|rich tapestry|testament to|ever-evolving|cutting-edge|groundbreaking|unparalleled|transformative power|seamless integration|pivotal role|vibrant ecosystem|beacon of)\b",
        message: "Potentially inflated or promotional wording (context-dependent; verify whether concrete evidence supports it).",
        suggestion: "Use specific, verifiable descriptors rather than broad hype adjectives.",
    },
    PhraseRule {
        category: PatternCategory::ArtificiallySophisticatedVocabulary,
        severity: Severity::Low,
        pattern: r"(?i)\b(utilization of|aforementioned|facilitates the implementation|operational framework|in order to|due to the fact that|in light of the fact that|with regard to|pertaining to|endeavor to|ascertain whether|commence|terminate|subsequent to|prior to|a plethora of|a myriad of)\b",
        message: "Unnecessarily wordy or stiff phrasing.",
        suggestion: "Consider simpler, more direct wording that preserves the exact meaning.",
    },
    PhraseRule {
        category: PatternCategory::UnnecessaryModifiers,
        severity: Severity::Low,
        pattern: r"(?i)\b(very unique|truly remarkable|deeply profound|extremely vital|absolutely essential|completely revolutionary|incredibly important|really very|basically essentially)\b",
        message: "Redundant or stacked intensifiers/modifiers.",
        suggestion: "Keep the single strongest word and cut redundant modifiers.",
    },
    PhraseRule {
        category: PatternCategory::ObviousExplanation,
        severity: Severity::Low,
        pattern: r"(?i)\b(needless to say|it goes without saying|as everyone knows|as we all know|in other words, this simply means)\b",
        message: "Filler statement introducing obvious or redundant explanation.",
        suggestion: "Remove the meta-commentary and state the point plainly.",
    },
    PhraseRule {
        category: PatternCategory::ParticipleTailing,
        severity: Severity::Medium,
        pattern: r"(?i),\s+(?:thereby\s+)?(?:ensuring|highlighting|underscoring|fostering|showcasing|reflecting|demonstrating|enabling|allowing|bolstering|reinforcing|solidifying|cementing|elevating)\s+[a-z]",
        message: "Trailing present-participle consequence clause (', ensuring/highlighting/underscoring...') adds synthetic cadence.",
        suggestion: "Split into two direct sentences or fold the result into a concrete main verb.",
    },
    PhraseRule {
        category: PatternCategory::ParagraphWrapUp,
        severity: Severity::Medium,
        pattern: r"(?i)\b(this ensures that|this highlights (?:the|how)|this underscores (?:the|how)|this demonstrates the importance of|by doing so,|ultimately, this|at its core,|plays a (?:crucial|pivotal|vital|key) role in|serves as a (?:vital|crucial|key|powerful) )\b",
        message: "Formulaic summary wrap-up or abstract framing phrase.",
        suggestion: "Cut the meta-summary and let the concrete facts or argument stand on their own.",
    },
    PhraseRule {
        category: PatternCategory::EnumeratedSignposting,
        severity: Severity::Medium,
        pattern: r"(?i)\b(it has (?:two|three|four|five) parts\.|suits this study for (?:two|three|four) reasons\.|(?:two|three|four|five) points stand out from the literature\.|the first clarifies|the second sets out|the third reviews)\b",
        message: "Enumerated 'tour-guide' roadmap framing in running prose.",
        suggestion: "Replace ordinal signposting ('First... Second... Third...') with integrated thematic synthesis.",
    },
    PhraseRule {
        category: PatternCategory::AphoristicEditorialTone,
        severity: Severity::Medium,
        pattern: r"(?i)\b(a caution is needed,\s*however\.|not simple mirror images\.|is a narrower idea\.|far from rare\b|different routes to the same outcome\b|would miss this\.|none of this [^.!?;]{3,60},\s*and none of it\b)",
        message: "Aphoristic essay cadence, litotes, or symmetrical rhetorical phrasing typical of polished LLM prose.",
        suggestion: "Express the distinction or empirical limit directly in conventional scholarly prose without rhetorical mic-drops or symmetrical echoes.",
    },
    PhraseRule {
        category: PatternCategory::SelfReferentialMetaNarration,
        severity: Severity::Medium,
        pattern: r"(?i)\b(this matters here because|where this chapter reports|this study adopts that broader meaning|that leaves open the question this study raises|these estimates should be read with some caution|the present study responds to these gaps by|shows how the levels are applied in this study|applied to this study,|in the present study,\s+[^.!?;]{3,50}\btherefore mean)\b",
        message: "Self-referential chapter or study meta-narration.",
        suggestion: "State the methodological choice, operational definition, or gap directly instead of narrating what the chapter does.",
    },
    PhraseRule {
        category: PatternCategory::EditorialAppositiveOrTail,
        severity: Severity::Medium,
        pattern: r"(?i)(,\s+a\s+(?:limitation|factor|distinction|pattern|trend|gap|challenge|finding|process|shift)\s+that\b|,\s+which\s+(?:suggests|indicates|reflects|shows|means)\s+that\b|,\s+which\s+are\s+the\s+stages\s+at\s+which\b|\bthe\s+distinction\s+matters\s+in\b|\bthe\s+burden\s+is\s+large\s+and\s+growing\b|\bwho\s+[a-z]+\b[^.!?;]{3,50},\s+who\s+[a-z]+\b[^.!?;]{3,50},?\s+and\s+who\s+[a-z]+\b)",
        message: "Clean-LLM editorial appositive, abstract commentary tail, or triple-parallel anaphora detected.",
        suggestion: "State the empirical limit or finding plainly without stepping back to label its significance or using rhetorical parallelism.",
    },
    PhraseRule {
        category: PatternCategory::GlossyPolicyRegister,
        severity: Severity::Medium,
        pattern: r"(?i)\b(remains one of the (?:primary|leading|major) (?:modifiable )?drivers|placing a heavy [^.!?;]{3,40} burden on|do not stem from [^.!?;]{3,35} alone\.|present a distinct context for examining|work beyond hospital walls|closely woven into daily life|gendered realities|fail to produce equitable outcomes|uniform lifestyle prescriptions|clinically meaningful reductions|foundational non-pharmacological)\b",
        message: "Glossy RLHF policy-brief phrasing detected (strongly associated with AI-generated register).",
        suggestion: "Rewrite in plain, grounded academic English using ordinary verbs and concrete nouns instead of prestige abstractions.",
    },
];

static COMPILED_RULES: LazyLock<Vec<(&'static PhraseRule, Regex)>> = LazyLock::new(|| {
    PHRASE_RULES
        .iter()
        .map(|r| (r, Regex::new(r.pattern).expect("valid pattern rule regex")))
        .collect()
});

static RE_FORCED_TRIAD: LazyLock<Regex> = LazyLock::new(|| {
    // Detect three-part noun/adjective lists with or without an Oxford comma
    // (e.g., "clarity, precision, and impact" or "roles, resources and exposures").
    Regex::new(r"(?i)\b([a-z]{4,}),\s+([a-z]{4,}),?\s+and\s+([a-z]{4,})\b").unwrap()
});

static RE_COMPOUND_AND_STITCH: LazyLock<Regex> = LazyLock::new(|| {
    // Detect repetitive ", and [new independent clause starter]" stitching typical of clean-LLM prose.
    Regex::new(r"(?i),\s+and\s+(?:a|an|the|some|both|these|this|those|it|they|levels|inactivity|insufficiency|in\s+[a-z]+)\b").unwrap()
});

static RE_TEXTBOOK_TEMPLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:refers to|is treated as|is expected to)\b").unwrap()
});

static RE_FRAMING_OPENER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Pooling|Understanding|Drawing|Building|Examining|Recognizing|Addressing|Despite|Across|Without|To secure|Although|While)\b").unwrap()
});

static RE_BOLD_SPAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*[^*\n]{2,60}\*\*").unwrap());

static TRANSITION_STARTERS: &[&str] = &[
    "moreover",
    "furthermore",
    "additionally",
    "however",
    "therefore",
    "consequently",
    "nevertheless",
    "nonetheless",
    "hence",
    "thus",
    "similarly",
    "in addition",
    "in contrast",
    "for instance",
    "in particular",
    "as a result",
    "on the other hand",
    "meanwhile",
    "ultimately",
];

/// Run configurable writing-pattern detection across `text` with context-aware thresholds.
pub fn detect_patterns(
    text: &str,
    context: WritingContext,
    config: &HumanizerConfig,
) -> Vec<PatternFinding> {
    let mut findings = Vec::new();
    let word_count = count_words(text).max(1);
    let profile = config.effective_profile(context);

    // 1. Phrase-level configurable rules (respecting style flags).
    for (rule, re) in COMPILED_RULES.iter() {
        if !is_category_enabled(rule.category, config) {
            continue;
        }
        // In academic/research contexts, mildly formal words like "prior to" or "subsequent to"
        // are softer advisory signals than in conversational prose.
        for m in re.find_iter(text) {
            findings.push(PatternFinding {
                category: rule.category,
                severity: rule.severity,
                matched_text: m.as_str().to_string(),
                message: rule.message.to_string(),
                suggestion: rule.suggestion.to_string(),
            });
        }
    }

    // 2. Forced three-part lists (triads): only flag when repeated (>= 2) in short/medium text,
    // because a single natural triad is fine!
    if config.style.avoid_forced_triads {
        let triads: Vec<String> = RE_FORCED_TRIAD
            .find_iter(text)
            .map(|m| m.as_str().to_string())
            .collect();
        let triad_threshold = if word_count < 180 { 2 } else { 3 };
        if triads.len() >= triad_threshold {
            findings.push(PatternFinding {
                category: PatternCategory::ForcedTriad,
                severity: Severity::Low,
                matched_text: triads.join(" | "),
                message: format!(
                    "Detected {} three-part lists in {} words, which can make rhythm feel formulaic.",
                    triads.len(),
                    word_count
                ),
                suggestion: "Vary list lengths (two items, single focused claim, or concrete examples) instead of defaulting to three-part lists.".to_string(),
            });
        }
    }

    // 3. Excessive em dash usage (context-aware rate per 100 words).
    if config.style.avoid_unnecessary_em_dashes {
        let em_count = text.matches('—').count() + text.matches(" -- ").count();
        let rate_per_100 = (em_count as f64) * 100.0 / (word_count as f64);
        let max_rate = profile.max_em_dashes_per_100_words.unwrap_or(1.0);
        if em_count >= 2 && rate_per_100 > max_rate {
            findings.push(PatternFinding {
                category: PatternCategory::ExcessiveEmDashes,
                severity: Severity::Medium,
                matched_text: format!("{em_count} em dashes ({rate_per_100:.1} per 100 words)"),
                message: format!(
                    "Em dash density ({rate_per_100:.1}/100 words) exceeds the {context} guideline ({max_rate:.1}/100 words)."
                ),
                suggestion: "Replace some em dashes with commas, parentheses, or separate sentences.".to_string(),
            });
        }
    }

    // 4. Unnecessary bold formatting in Markdown.
    if config.style.avoid_excessive_bold {
        let bold_count = RE_BOLD_SPAN.find_iter(text).count();
        let bold_rate = (bold_count as f64) * 100.0 / (word_count as f64);
        if bold_count >= 4 && bold_rate > 2.5 {
            findings.push(PatternFinding {
                category: PatternCategory::UnnecessaryBoldFormatting,
                severity: Severity::Low,
                matched_text: format!("{bold_count} bold spans"),
                message: format!(
                    "Frequent inline bold emphasis ({bold_count} spans; {bold_rate:.1} per 100 words)."
                ),
                suggestion: "Reserve bold text for headings or genuinely critical callouts rather than emphasizing routine phrases.".to_string(),
            });
        }
    }

    // 5. Excessive transitions (consecutive sentences or high ratio).
    let sentences = split_sentences(text);
    if sentences.len() >= 3 {
        let mut transition_count = 0usize;
        let mut consecutive_transitions = 0usize;
        let mut max_consecutive = 0usize;

        for s in &sentences {
            let lower = s.text.trim_start().to_ascii_lowercase();
            let starts_with_trans = TRANSITION_STARTERS
                .iter()
                .any(|&t| lower.starts_with(t) && lower[t.len()..].starts_with(|c: char| c == ',' || c == ' '));
            if starts_with_trans {
                transition_count += 1;
                consecutive_transitions += 1;
                max_consecutive = max_consecutive.max(consecutive_transitions);
            } else {
                consecutive_transitions = 0;
            }
        }

        let ratio = transition_count as f64 / sentences.len() as f64;
        if max_consecutive >= 2 || (transition_count >= 3 && ratio > 0.35) {
            findings.push(PatternFinding {
                category: PatternCategory::ExcessiveTransitions,
                severity: Severity::Medium,
                matched_text: format!(
                    "{transition_count}/{} sentences begin with formal transitions (max consecutive: {max_consecutive})",
                    sentences.len()
                ),
                message: "Heavy use of sentence-initial transition words creates mechanical pacing.".to_string(),
                suggestion: "Let logical flow carry adjacent sentences and avoid consecutive transition openers.".to_string(),
            });
        }
    }

    // 6. Excessive passive voice (structural be-aux + past participle check, context-aware threshold).
    let passive_sentences = count_passive_sentences(&sentences);
    if sentences.len() >= 3 {
        let passive_ratio = passive_sentences as f64 / sentences.len() as f64;
        let threshold = match context {
            WritingContext::Academic | WritingContext::Research => 0.55,
            WritingContext::TechnicalDocs => 0.40,
            _ => 0.30,
        };
        if passive_sentences >= 2 && passive_ratio > threshold {
            findings.push(PatternFinding {
                category: PatternCategory::ExcessivePassiveVoice,
                severity: Severity::Medium,
                matched_text: format!(
                    "{passive_sentences}/{} sentences ({:.0}%)",
                    sentences.len(),
                    passive_ratio * 100.0
                ),
                message: format!(
                    "Passive voice appears in {:.0}% of sentences (above {:.0}% target for {context}).",
                    passive_ratio * 100.0,
                    threshold * 100.0
                ),
                suggestion: "Prefer active voice where identifying the actor makes the sentence clearer.".to_string(),
            });
        }
    }

    // 7. Structural check for enumerated ordinal chains ("First, ... Second, ...") inside a single prose paragraph.
    let paragraphs = split_paragraphs(text);
    for para in &paragraphs {
        let lower = para.to_ascii_lowercase();
        let has_first = lower.contains("first, ") || lower.starts_with("first,");
        let has_second = lower.contains("second, ");
        if has_first && has_second {
            let has_third = lower.contains("third, ");
            let label = if has_third {
                "First, ... Second, ... Third, ..."
            } else {
                "First, ... Second, ..."
            };
            findings.push(PatternFinding {
                category: PatternCategory::EnumeratedSignposting,
                severity: Severity::Medium,
                matched_text: label.to_string(),
                message: "Inline ordinal enumeration inside a single prose paragraph creates a formulaic roadmap cadence.".to_string(),
                suggestion: "Weave the points into connected prose without numbered 'First, ... Second, ...' signposts.".to_string(),
            });
        }
    }

    // 8. Repetitive ", and [clause]" compound stitching (authentic academic baseline ~1.0 per 1k words).
    let stitch_count = RE_COMPOUND_AND_STITCH.find_iter(text).count();
    let stitch_rate = (stitch_count as f64) * 1000.0 / (word_count as f64);
    if stitch_count >= 3 && stitch_rate > 4.0 {
        findings.push(PatternFinding {
            category: PatternCategory::CompoundAndStitching,
            severity: Severity::Medium,
            matched_text: format!("{stitch_count} occurrences ({stitch_rate:.1} per 1,000 words)"),
            message: format!(
                "Frequent ', and [clause]' stitching ({stitch_rate:.1}/1,000 words) creates a synthetic compound cadence."
            ),
            suggestion: "Break glued pairs into separate sentences, subordinate with 'although'/'whereas'/'because', or use a semicolon where clauses are closely tied.".to_string(),
        });
    }

    // 9. Repeated dictionary/textbook templates ("refers to", "is treated as", "is expected to").
    let template_hits: Vec<String> = RE_TEXTBOOK_TEMPLATE
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect();
    if template_hits.len() >= 3 {
        findings.push(PatternFinding {
            category: PatternCategory::TextbookDefinitionTemplate,
            severity: Severity::Low,
            matched_text: template_hits.join(" | "),
            message: format!(
                "Repeated textbook definition/variable templates ({} hits) make prose read like a generic outline.",
                template_hits.len()
            ),
            suggestion: "Integrate definitions and variable roles naturally into the scholarly argument instead of repeating 'refers to' or 'is expected to'.".to_string(),
        });
    }

    // 10. Cookie-cutter paragraph symmetry: >=5 substantive paragraphs all tightly clustered in length.
    let body_paras: Vec<(usize, usize)> = paragraphs
        .iter()
        .filter_map(|p| {
            let wc = count_words(p);
            if wc >= 45 {
                Some((wc, split_sentences(p).len()))
            } else {
                None
            }
        })
        .collect();
    if body_paras.len() >= 5 {
        let mean_wc = body_paras.iter().map(|(w, _)| *w as f64).sum::<f64>() / body_paras.len() as f64;
        let var_wc = body_paras
            .iter()
            .map(|(w, _)| {
                let d = *w as f64 - mean_wc;
                d * d
            })
            .sum::<f64>()
            / body_paras.len() as f64;
        let para_cv = if mean_wc > 0.0 { var_wc.sqrt() / mean_wc } else { 1.0 };
        let all_mini = body_paras.iter().all(|(_, sc)| (3..=5).contains(sc));
        if all_mini && para_cv < 0.28 {
            findings.push(PatternFinding {
                category: PatternCategory::RepeatedParagraphStructure,
                severity: Severity::Medium,
                matched_text: format!(
                    "{} consecutive 3-5 sentence paragraphs (word-count CV {:.2})",
                    body_paras.len(),
                    para_cv
                ),
                message: "Uniform 3-5 sentence mini-paragraphs create a predictable AI template rhythm.".to_string(),
                suggestion: "Vary paragraph lengths substantially by merging tightly related points into fuller analytical synthesis paragraphs alongside shorter focused ones.".to_string(),
            });
        }
    }

    // 11. Framing-participle / concessive sentence openers (empirical baseline ~1.5% vs >20% in glossy LLM prose).
    if sentences.len() >= 8 {
        let frame_count = sentences
            .iter()
            .filter(|s| RE_FRAMING_OPENER.is_match(s.text.trim_start()))
            .count();
        let frame_pct = (frame_count as f64) * 100.0 / (sentences.len() as f64);
        if frame_count >= 3 && frame_pct >= 12.0 {
            findings.push(PatternFinding {
                category: PatternCategory::FramingParticipleOpeners,
                severity: Severity::Medium,
                matched_text: format!(
                    "{frame_count}/{} sentences ({frame_pct:.1}%) start with framing participles or concessive clauses",
                    sentences.len()
                ),
                message: "High rate of framing-participle/concessive openers ('Pooling...', 'Despite...', 'Understanding...', 'Across...') signals glossy AI essay cadence.".to_string(),
                suggestion: "Open most sentences directly with the concrete subject, author, population, or location.".to_string(),
            });
        }
    }

    // 12. Glossy Latinate word-length density (authentic academic baseline ~5.4 letters, ~26% >=8 letters).
    let tokens = word_tokens(text);
    if tokens.len() >= 120 {
        let avg_len = tokens.iter().map(|t| t.lower.len() as f64).sum::<f64>() / tokens.len() as f64;
        let long_pct = tokens.iter().filter(|t| t.lower.len() >= 8).count() as f64 * 100.0 / tokens.len() as f64;
        if avg_len >= 5.75 && long_pct >= 30.0 {
            findings.push(PatternFinding {
                category: PatternCategory::GlossyPolicyRegister,
                severity: Severity::Medium,
                matched_text: format!(
                    "mean word length {avg_len:.2} chars; {long_pct:.1}% words >=8 letters"
                ),
                message: "Dense abstract/Latinate register exceeds plain academic readability (~5.2–5.4 chars, ~23–26% long words).".to_string(),
                suggestion: "Replace stacked abstract modifiers and long nominalizations with ordinary verbs and plain connecting clauses.".to_string(),
            });
        }
    }

    findings
}

/// Detect whether a sentence contains a passive-voice verbal group (`be` auxiliary + optional adverb + past participle).
pub fn is_passive_sentence(sentence: &str) -> bool {
    let words = word_tokens(sentence);
    let be_forms = ["am", "is", "are", "was", "were", "be", "been", "being"];

    for i in 0..words.len() {
        if be_forms.contains(&words[i].lower.as_str()) {
            // Check next word or next+1 (allowing a single adverb like "was carefully conducted").
            for offset in 1..=2 {
                if let Some(next) = words.get(i + offset) {
                    if offset == 1 && next.lower.ends_with("ly") {
                        continue;
                    }
                    if is_past_participle(&next.lower) && next.lower != "been" {
                        return true;
                    }
                    break;
                }
            }
        }
    }
    false
}

pub fn count_passive_sentences(sentences: &[crate::linguistic::sentences::SentenceSpan]) -> usize {
    sentences
        .iter()
        .filter(|s| is_passive_sentence(&s.text))
        .count()
}

fn is_category_enabled(category: PatternCategory, config: &HumanizerConfig) -> bool {
    match category {
        PatternCategory::GenericIntroduction => config.style.avoid_generic_introductions,
        PatternCategory::RepetitiveConclusion => config.style.avoid_repetitive_conclusions,
        PatternCategory::ChatbotFraming => config.style.avoid_chatbot_framing,
        PatternCategory::ForcedTriad => config.style.avoid_forced_triads,
        PatternCategory::ExcessiveEmDashes => config.style.avoid_unnecessary_em_dashes,
        PatternCategory::UnnecessaryBoldFormatting => config.style.avoid_excessive_bold,
        _ => true,
    }
}

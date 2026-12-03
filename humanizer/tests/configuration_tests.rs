use humanizer::config::{HumanizerConfig, WritingContext};
use std::path::Path;
use std::str::FromStr;

#[test]
fn default_toml_template_parses_and_validates() {
    let tpl = HumanizerConfig::default_toml_template();
    let cfg = HumanizerConfig::from_toml_str(&tpl, Path::new("humanizer.toml"))
        .expect("default humanizer.toml should be valid");

    assert_eq!(cfg.general.language, "en");
    assert_eq!(cfg.general.seed, 42);
    assert!(cfg.academic.expand_contractions);
    assert!((cfg.transformations.passive_voice_probability - 0.20).abs() < 1e-9);
    assert!((cfg.transformations.synonym_replacement_probability - 0.30).abs() < 1e-9);
    assert!((cfg.transformations.academic_transition_probability - 0.30).abs() < 1e-9);
}

#[test]
fn rejects_out_of_range_probability() {
    let bad = r#"
[transformations]
passive_voice_probability = 1.5
"#;
    let err = HumanizerConfig::from_toml_str(bad, Path::new("bad.toml")).unwrap_err();
    assert!(err.to_string().contains("passive_voice_probability"));
}

#[test]
fn rejects_unknown_context_section() {
    let bad = r#"
[contexts.alien_poetry]
allow_contractions = true
"#;
    let err = HumanizerConfig::from_toml_str(bad, Path::new("bad.toml")).unwrap_err();
    assert!(err.to_string().contains("alien_poetry"));
}

#[test]
fn parses_all_13_context_names_and_aliases() {
    for ctx in WritingContext::ALL {
        let parsed = WritingContext::from_str(ctx.as_str()).unwrap();
        assert_eq!(parsed, ctx);
    }
    assert_eq!(
        WritingContext::from_str("cover_letter").unwrap(),
        WritingContext::JobApplication
    );
    assert_eq!(
        WritingContext::from_str("technical-docs").unwrap(),
        WritingContext::TechnicalDocs
    );
}

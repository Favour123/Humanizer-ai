# Development Guide

## Toolchain Requirements

- Stable Rust `>= 1.80` (`edition = "2021"`).
- No Python or external API credentials are required for development or testing.

## Building & Running Tests

```bash
# Type-check all targets (lib, bin, integration tests, benchmarks)
cargo check --all-targets

# Run all unit and integration tests
cargo test

# Run the CLI directly without installing
cargo run -- analyze examples/professional-input.md --context professional

# Run Criterion micro-benchmarks
cargo bench

# Format and lint
cargo fmt --check
cargo clippy --all-targets
```

### Windows Toolchain Note

If your Windows machine has Visual Studio Build Tools without the Windows 10/11 SDK (`LNK1181: cannot open input file 'kernel32.lib'`), you can compile and run tests cleanly using the self-contained GNU toolchain:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
cargo +stable-x86_64-pc-windows-gnu test
```

## Project Layout

- `skills/humanizer/SKILL.md` — Canonical Agent Skill (mirrored at root `SKILL.md`).
- `skills/humanizer/references/` — Modular writing-context and semantic-preservation reference guides.
- `src/` — Rust library crate and CLI binary.
- `tests/` — Integration, semantic-preservation, property-based (`proptest`), academic, configuration, analyzer, evaluator, and CLI tests (`assert_cmd`).
- `benches/` — Criterion performance benchmarks.
- `examples/` — Realistic sample inputs for academic, professional, and conversational workflows.
- `scripts/` — Cross-platform installers (`install.sh`, `install.ps1`).

## Extending the Engine

- **Adding a new writing pattern**: Add a configurable `PhraseRule` or structural detector in `src/analyzer/ai_patterns.rs` and cover it in `tests/analyzer_tests.rs`.
- **Adding a custom `EmbeddingProvider`**: Implement `humanizer::linguistic::embeddings::EmbeddingProvider` and pass it into `AcademicHumanizer::new(&config, &provider)`.
- **Adding irregular verbs or synonyms**: Extend `IRREGULAR_VERBS` in `src/linguistic/morphology.rs` or `SYNONYM_ENTRIES` in `src/linguistic/synonyms.rs`, and add regression tests in `tests/academic_tests.rs`.

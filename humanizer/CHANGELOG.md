# Changelog

All notable changes to Humanizer will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-03

### Added
- Canonical Agent Skill (`skills/humanizer/SKILL.md` + 5 modular reference documents) compliant with the `agentskills.io` specification.
- Rust deterministic engine (`humanizer` library & CLI) supporting all 13 writing contexts with zero Python runtime or external API key dependencies.
- Semantic protection span masker/unmasker (`⟪HPROT_N⟫`) and independent post-transform invariant verifier covering code blocks, inline code, math, URLs, emails, citations, direct quotes, dates, numbers, and technical terms.
- Rust-native `AcademicHumanizer` module with context-aware contraction expansion, possessive protection, logically-gated non-consecutive academic transitions, conservative tense/agreement-preserving passive voice conversion, and seeded collocation-guarded synonym selection.
- Configurable 16-category writing-pattern analyzer, readability metrics (Flesch Reading Ease, FK Grade, Coleman-Liau), repetition analyzer, sentence-length distribution analyzer, and writing-characteristic quality evaluator.
- CLI commands: `analyze`, `humanize`, `academic`, `professional`, `conversational`, `check`, `config init`, `config validate`, and `version` with stdin, file, JSON/Markdown/text output, parallel batching via Rayon, recursive directory traversal, and overwrite protection.
- Verified platform integrations for Claude Code (`.claude-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`, `.cursor/rules/humanizer.mdc`), Gemini CLI (`gemini-extension.json`), Antigravity, OpenAI Codex, and documented ChatGPT workflows.
- Cross-platform installation scripts (`scripts/install.sh`, `scripts/install.ps1`) and comprehensive integration/property test suites.

# Contributing to Humanizer

Contributions are welcome across both the **Agent Skill layer** and the **Rust Engine**.

## Engineering Principles

1. **Preserve meaning above all else.** Never merge a transformation that can alter numbers, dates, citations, URLs, code, quotes, or domain terminology.
2. **Avoid brittle regex grammar hacks.** Prefer conservative, lexicon-backed structural checks (skipping ambiguous sentences cleanly) over aggressive replacements that produce broken prose.
3. **Avoid rigid banned-word blacklists.** Pattern detection must be configurable and context-aware.
4. **Stay honest in evaluation and claims.** Never label heuristic writing-quality scores as human-vs-AI authorship probabilities or promise AI-detector bypass.
5. **Keep runtime dependencies minimal.** Do not introduce Python dependencies or mandatory external API keys.
6. **Keep one canonical `SKILL.md`.** Update `skills/humanizer/SKILL.md` and keep root `SKILL.md` synchronized.

## Submitting Changes

1. Fork the repository and create a topic branch.
2. Add or update tests in `tests/` covering both positive cases and edge/negative cases (especially semantic preservation).
3. Run `cargo test` and verify all tests pass cleanly.
4. Update relevant documentation under `docs/` if CLI flags, config keys, or platform manifests changed.
5. Open a pull request describing the motivation, behavior changes, and test results.

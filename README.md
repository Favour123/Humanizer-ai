# Humanizer

**A production-quality, cross-platform AI Humanizer Agent Skill powered by Rust.**

Humanizer combines two modular layers:

1. **Agent Skill Layer (`skills/humanizer/SKILL.md`)** — Follows the open [Agent Skills specification](https://agentskills.io/specification) so compatible AI coding agents and assistants (Claude Code, Cursor, Gemini CLI, Antigravity, OpenAI Codex, and ChatGPT skill workflows) automatically recognize when to humanize, clarify, or refine prose while strictly preserving meaning.
2. **Rust Engine (`humanizer` CLI & library)** — A standalone, deterministic, zero-Python, zero-API-key text analysis, semantic-protection, and linguistic transformation engine supporting 13 writing contexts and an AcademicTextHumanizer-inspired academic transformation pipeline.

---

## Key Capabilities

- **Simplifies unnecessarily complex phrasing** while keeping technical precision and intended meaning intact.
  - *Before:* `"Utilization of the aforementioned methodology facilitates the implementation of an effective operational framework."`
  - *After:* `"Using this method helps establish an effective way of working."`
- **Configurable writing-pattern diagnostics** across 16 pattern categories (generic introductions, chatbot framing, formulaic contrasts, forced three-part lists, repetitive sentence openings, excessive transitions, em dash density, inline bold overuse, stacked modifiers, and more) — without relying on a rigid banned-word blacklist.
- **13 writing contexts** with tailored rules and thresholds: `academic`, `professional`, `conversational`, `business`, `email`, `job_application`, `linkedin`, `blog`, `technical_docs`, `research`, `social_media`, `creative`, and `general`.
- **Rust-native Academic Humanizer**:
  - Case-preserving contraction expansion with curly-apostrophe handling, possessive protection (`John's research`), and context-aware `'s` (`is`/`has`) and `'d` (`would`/`had`) disambiguation.
  - Logically-gated academic transitions (never inserted randomly, never consecutive, never duplicated in a paragraph).
  - Optional conservative passive-voice conversion supporting regular and 110+ irregular verbs, tense/agreement preservation, and strict rejection of intransitive/copular/ambiguous clauses.
  - Optional context-guarded, inflection-preserving synonym selection ranked via a replaceable `EmbeddingProvider` trait.
- **Strict semantic preservation**: Masks and verifies code blocks, inline code, LaTeX math, URLs, emails, citations, direct quotes, dates, numbers, percentages, financial values, and technical terms — rolling back safely if any invariant fails.
- **Honest writing-quality evaluation**: Scores clarity, readability, repetition, sentence variety, vocabulary balance, transition balance, structural consistency, and semantic preservation — explicitly reporting writing characteristics rather than claiming to detect human-vs-AI authorship.

---

## Quick Start

> **Note:** Installing the **Agent Skill** and installing the **Rust CLI** are independent steps. The Agent Skill works standalone in any compatible AI assistant; installing the Rust CLI unlocks local deterministic analysis, batch processing, and post-edit verification.

### 1. Install the Agent Skill

**macOS / Linux:**
```bash
./scripts/install.sh --all-skills
```

**Windows (PowerShell):**
```powershell
.\scripts\install.ps1 -AllSkills
```

Or install for a single platform (`--claude`, `--cursor`, `--gemini`, `--antigravity`, `--codex`, or `--project /path/to/repo`). See [INSTALLATION.md](humanizer/INSTALLATION.md) and [docs/PLATFORM_INTEGRATIONS.md](humanizer/docs/PLATFORM_INTEGRATIONS.md) for platform-specific manifests and web workflows.

### 2. Use on the Web (Claude Web, Gemini Web & ChatGPT Web)

The Agent Skill works standalone in web AI apps without installing Rust. First, package `skills/humanizer/` as a ZIP archive (keeping the `humanizer/` folder at the top level of the ZIP):

**Windows (PowerShell):**
```powershell
Compress-Archive -Path .\humanizer\skills\humanizer -DestinationPath .\humanizer.zip -Force
```

**macOS / Linux:**
```bash
(cd humanizer/skills && zip -r ../../humanizer.zip humanizer)
```

- **Claude Web (`claude.ai`) & Claude Desktop**:
  1. Go to **Settings → Capabilities** and enable **Code execution and file creation**.
  2. Open **Customize → Skills → `+` → Upload a skill**, upload `humanizer.zip`, and toggle **humanizer** ON.
  3. *Alternative (Claude Projects)*: Paste `humanizer/skills/humanizer/SKILL.md` into **Project Instructions** and upload `humanizer/skills/humanizer/references/*.md` into **Project Knowledge**.
- **Gemini Web (`gemini.google.com`)**:
  1. Open the sidebar → **Customize → Skills** (or **More → Skills**).
  2. Click **Create → Upload** and upload `humanizer.zip` (or the `humanizer/skills/humanizer/` folder).
  3. Trigger it in any chat via `/humanizer` or `@humanizer` (or naturally ask Gemini to humanize/rewrite text).
  4. *Alternative (if your account shows Gems)*: Create a Gem, paste `humanizer/skills/humanizer/SKILL.md` into **Instructions**, and upload `humanizer/skills/humanizer/references/*.md` under **Knowledge**.
- **ChatGPT Web (`chatgpt.com`)**:
  1. **ChatGPT Projects**: Create a Project, paste `humanizer/skills/humanizer/SKILL.md` into **Project Instructions**, and upload the 5 files from `humanizer/skills/humanizer/references/` into **Project Files**.
  2. **Custom GPTs**: Go to **Explore GPTs → Create**, paste `humanizer/skills/humanizer/SKILL.md` into **Instructions**, and upload `humanizer/skills/humanizer/references/*.md` under **Knowledge**.
  3. **ChatGPT Skills** *(Enterprise / Business / supported plans)*: Upload `humanizer.zip` (or `SKILL.md` + `references/*.md`) in your workspace skills settings.

### 3. Install the Rust CLI

```bash
cd humanizer
cargo install --path . --locked
humanizer version
```

### 4. Try the CLI

```bash
# Generate a default humanizer.toml configuration file
humanizer config init

# Analyze an article and emit structured JSON diagnostics
humanizer analyze examples/professional-input.md --context professional --format json

# Apply academic transformations with reproducible seed
humanizer academic examples/academic-input.md --seed 42 --output academic-output.md

# Humanize professional prose
humanizer humanize examples/professional-input.md --style professional --seed 42

# Run quality and semantic-preservation checks without modifying the original
humanizer check examples/conversational-input.md --context conversational --format markdown
```

---

## Documentation

- [ARCHITECTURE.md](humanizer/ARCHITECTURE.md) — System design, linguistic pipeline, and honest NLP boundaries
- [INSTALLATION.md](humanizer/INSTALLATION.md) — Skill vs. CLI installation across Windows, Linux, and macOS
- [DEVELOPMENT.md](humanizer/DEVELOPMENT.md) — Building, testing, benchmarking, and toolchain notes
- [docs/USAGE.md](humanizer/docs/USAGE.md) — Complete CLI command reference and examples
- [docs/CONFIGURATION.md](humanizer/docs/CONFIGURATION.md) — `humanizer.toml` schema and context overrides
- [docs/AGENT_SKILLS.md](humanizer/docs/AGENT_SKILLS.md) — How the canonical `SKILL.md` activates and operates
- [docs/PLATFORM_INTEGRATIONS.md](humanizer/docs/PLATFORM_INTEGRATIONS.md) — Claude, Cursor, Gemini, Antigravity, Codex, and ChatGPT details (CLI & Web)
- [docs/RUST_ENGINE.md](humanizer/docs/RUST_ENGINE.md) — Library crate API, embedding providers, and protection invariants
- [docs/ACADEMIC_HUMANIZATION.md](humanizer/docs/ACADEMIC_HUMANIZATION.md) — Academic mode algorithms and grammatical safeguards

## Ethical Scope

Humanizer is a writing-clarity and editorial-quality tool. It does **not** claim or guarantee bypassing AI detectors, does **not** fabricate facts or citations, and never overwrites user files without explicit permission (`--force`).

## License

MIT — see [LICENSE](humanizer/LICENSE).

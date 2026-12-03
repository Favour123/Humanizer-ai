# Agent Skills Specification & Integration

Humanizer implements the open [Agent Skills specification](https://agentskills.io/specification).

## Canonical Structure

```text
skills/humanizer/
├── SKILL.md
└── references/
    ├── humanization-rules.md
    ├── academic-writing.md
    ├── professional-writing.md
    ├── conversational-writing.md
    └── semantic-preservation.md
```

The root `SKILL.md` mirrors the canonical skill for environments that inspect repository roots directly, while referencing the same single set of reference documents under `skills/humanizer/references/`.

## Progressive Disclosure

Compatible AI assistants load Agent Skills in three lightweight stages:

1. **Discovery**: At startup, the assistant reads only the YAML frontmatter (`name` and `description`) from `SKILL.md`.
2. **Activation**: When a user's request involves drafting, editing, clarifying, or humanizing prose across any of the 13 supported writing contexts, the assistant activates `humanizer` and loads the full `SKILL.md` workflow.
3. **Reference Loading**: Based on the detected context, the assistant reads only the relevant file(s) from `references/` (for example, `academic-writing.md` and `semantic-preservation.md`) to conserve context tokens.

## Frontmatter Validation

- `name`: `humanizer` (lowercase alphanumeric, <= 64 chars, matches parent directory `skills/humanizer/`).
- `description`: Detailed trigger description (< 1,024 chars) covering purpose and activation conditions.
- `license`: `MIT`.
- `compatibility`: Explicitly documents standalone operation plus optional pairing with the local Rust `humanizer` CLI.
- `metadata`: Version, author, specification URL, and engine identifier.

## Pairing the Skill with the Rust Engine

The Agent Skill does **not** require the Rust CLI to function. However, when the `humanizer` binary is available on `PATH`, `SKILL.md` guides assistants to:
1. Run `humanizer analyze <file> --context <ctx> --format json` to obtain objective pattern, readability, and repetition diagnostics before editing.
2. Optionally run `humanizer academic` or `humanizer humanize` for deterministic preprocessing.
3. Perform intelligent, context-aware rewriting as the AI assistant.
4. Run `humanizer check <file> --context <ctx>` to verify semantic-preservation invariants and writing-characteristic metrics after editing.

# Platform Integrations

Humanizer avoids duplicating skill logic across platforms. Every supported integration points to or packages the single canonical skill in [`skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md).

## Compatibility Matrix

| Platform | Integration Mechanism | Manifest / Location | Verified Support |
| :--- | :--- | :--- | :--- |
| **Claude Code** | Native Plugin + Skills | `.claude-plugin/plugin.json` + `skills/humanizer/SKILL.md` | Yes |
| **Cursor** | Native Plugin + Skills + `.mdc` Rule | `.cursor-plugin/plugin.json` + `.cursor/rules/humanizer.mdc` + `skills/humanizer/SKILL.md` | Yes |
| **Gemini CLI** | Native Extension + `/skills` | `gemini-extension.json` + `skills/humanizer/SKILL.md` | Yes |
| **Antigravity** | `.agents/skills/` or `agy plugin install` | `skills/humanizer/SKILL.md` (compatible with `gemini-extension.json` / `.claude-plugin/plugin.json`) | Yes |
| **OpenAI Codex** | Open Agent Skills discovery | `.agents/skills/humanizer/SKILL.md` or `$CODEX_HOME/skills/humanizer/SKILL.md` | Yes |
| **ChatGPT** | Skill upload / Projects / Custom GPT | Manual upload of `skills/humanizer/SKILL.md` & `references/*.md` (no local plugin manifest) | Documented workflow |

---

## 1. Claude Code

- Manifest: `.claude-plugin/plugin.json`
- Discovery: Claude Code automatically discovers `skills/humanizer/SKILL.md` from the plugin root.
- Standalone install: `./scripts/install.sh --claude` or `.\scripts\install.ps1 -Claude` (installs into `~/.claude/skills/humanizer/` or `<project>/.claude/skills/humanizer/`).

## 2. Cursor

- Manifest: `.cursor-plugin/plugin.json`
- Optional Intelligent Rule: `.cursor/rules/humanizer.mdc` (`alwaysApply: false`, scoped to prose/doc globs).
- Standalone install: `./scripts/install.sh --cursor` or `.\scripts\install.ps1 -Cursor`.

## 3. Gemini CLI

- Manifest: `gemini-extension.json` at the repository root (see `gemini-plugin/README.md`).
- Link locally:
  ```bash
  gemini extensions link /path/to/humanizer
  ```
- Or install standalone skill: `./scripts/install.sh --gemini` / `.\scripts\install.ps1 -Gemini`.

## 4. Antigravity

- Workspace discovery: copy `skills/humanizer/` to `.agents/skills/humanizer/`.
- Global discovery: `./scripts/install.sh --antigravity` or `.\scripts\install.ps1 -Antigravity` (installs to `~/.gemini/config/skills/humanizer/`).
- Plugin import: `agy plugin install` can also import the repository via `gemini-extension.json` or `.claude-plugin/plugin.json`.

## 5. OpenAI Codex

- Workspace discovery: `.agents/skills/humanizer/SKILL.md`.
- Global discovery: `./scripts/install.sh --codex` or `.\scripts\install.ps1 -Codex` (installs to `$CODEX_HOME/skills/humanizer/`).

## 6. ChatGPT

Legacy ChatGPT Plugins (`.well-known/ai-plugin.json`) were retired by OpenAI. Rather than fabricating an unsupported manifest, `chatgpt-plugin/README.md` documents how to upload `skills/humanizer/SKILL.md` and `skills/humanizer/references/*.md` into ChatGPT Skills, Projects, or Custom GPTs.

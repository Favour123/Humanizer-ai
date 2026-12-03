# ChatGPT & OpenAI Codex Integration

## Important Clarification About `chatgpt-plugin/`

Legacy ChatGPT Plugins (`.well-known/ai-plugin.json`) were deprecated and retired by OpenAI. This project intentionally does **not** ship a fake or non-functional plugin manifest.

Instead, OpenAI supports two active, documented workflows for using the Humanizer Skill:

---

## 1. OpenAI Codex (CLI, IDE Extension, and Desktop App)

OpenAI Codex natively supports the open **Agent Skills specification** (`SKILL.md`).

### Installation

Copy the canonical [`../skills/humanizer/`](../skills/humanizer/) folder into one of Codex's skill discovery directories:

- **Repository scope**: `.agents/skills/humanizer/`
- **User global scope**: `$CODEX_HOME/skills/humanizer/` (typically `~/.codex/skills/humanizer/`)

Or run the provided installer script:
- macOS / Linux: `./scripts/install.sh --codex`
- Windows (PowerShell): `.\scripts\install.ps1 -Codex`

If the `humanizer` Rust CLI is also installed on your `PATH`, Codex can run `humanizer analyze`, `humanizer academic`, and `humanizer check` directly during editing tasks.

---

## 2. ChatGPT (Web / Projects / Custom GPTs / Skills Upload)

For ChatGPT web and workspace environments:

1. **ChatGPT Skills / Projects (where supported by your plan)**: Upload [`../skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md) and the files in [`../skills/humanizer/references/`](../skills/humanizer/references/) as project knowledge or a workspace skill bundle.
2. **Custom GPTs**:
   - Paste the workflow instructions from `skills/humanizer/SKILL.md` into the Custom GPT's **Instructions** field.
   - Upload the 5 reference guides from `skills/humanizer/references/` into the Custom GPT's **Knowledge** files.
   - Note that the ChatGPT web interface does not run local Rust binaries directly; the Skill layer operates standalone, while the local Rust CLI can be used alongside it on your machine or inside Codex.

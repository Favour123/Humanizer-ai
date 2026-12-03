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

## 2. ChatGPT Web (`chatgpt.com`)

Because the ChatGPT web interface does not execute local Rust binaries directly, the Agent Skill runs standalone (you can still pair it locally with the `humanizer` CLI on your machine or inside Codex).

### Option A: ChatGPT Projects (Fastest for Everyday Use)

1. Open [chatgpt.com](https://chatgpt.com) and create a new **Project** (e.g., *Humanizer*).
2. Open **Project Instructions** and paste the contents of [`../skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md).
3. Upload the 5 reference files from [`../skills/humanizer/references/`](../skills/humanizer/references/) into **Project Files**.
4. Any chat inside that Project will automatically follow the Humanizer rules and semantic-preservation checklist.

### Option B: Custom GPT

1. Go to **Explore GPTs → Create → Configure**.
2. Name the GPT **Humanizer** and paste [`../skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md) into **Instructions**.
3. Upload the 5 files from [`../skills/humanizer/references/`](../skills/humanizer/references/) under **Knowledge**.
4. Save (private or workspace-only) and mention `@Humanizer` or open the GPT whenever you want to rewrite or polish prose.

### Option C: ChatGPT Skills (Enterprise / Business / Supported Plans)

1. Package `skills/humanizer/` as `humanizer.zip`:
   - **Windows (PowerShell)**: `Compress-Archive -Path .\skills\humanizer -DestinationPath .\humanizer.zip -Force`
   - **macOS / Linux**: `(cd skills && zip -r ../humanizer.zip humanizer)`
2. Upload `humanizer.zip` (or `skills/humanizer/SKILL.md` + `references/*.md`) through your ChatGPT Skills / Workspace management panel.

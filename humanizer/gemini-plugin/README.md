# Gemini CLI & Antigravity Integration

## Gemini CLI

Gemini CLI uses **`gemini-extension.json`** at the root of an extension directory alongside a `skills/` folder containing `SKILL.md` files (following the open Agent Skills specification).

This repository places the real manifest at [`../gemini-extension.json`](../gemini-extension.json) so that Gemini CLI can load the canonical [`../skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md) directly without duplicating skill files.

### Install in Gemini CLI

**Option 1: Link or install as a Gemini CLI Extension**

```bash
gemini extensions link /path/to/humanizer
```

Then verify inside a Gemini CLI session:

```text
/skills list
/skills enable humanizer
```

**Option 2: Install as a standalone Gemini CLI Skill**

Copy `skills/humanizer/` to:
- Project scope: `.gemini/skills/humanizer/`
- User scope: `~/.gemini/skills/humanizer/`

Or run:
- macOS / Linux: `./scripts/install.sh --gemini`
- Windows (PowerShell): `.\scripts\install.ps1 -Gemini`

---

## Antigravity

Antigravity natively discovers Agent Skills in:
- Workspace scope: `.agents/skills/humanizer/SKILL.md`
- Global scope: `~/.gemini/config/skills/humanizer/SKILL.md`

Antigravity's `agy plugin install` can also import extensions packaged with `gemini-extension.json` or `.claude-plugin/plugin.json`.

Or run:
- macOS / Linux: `./scripts/install.sh --antigravity`
- Windows (PowerShell): `.\scripts\install.ps1 -Antigravity`

---

## Gemini Web (`gemini.google.com`)

Gemini Web supports uploading Agent Skills directly (`SKILL.md` + supporting reference files).

### Option A: Upload as a Gemini Skill (Recommended)

1. Package `skills/humanizer/` into `humanizer.zip` (or upload the `skills/humanizer/` folder directly):
   - **Windows (PowerShell)**: `Compress-Archive -Path .\skills\humanizer -DestinationPath .\humanizer.zip -Force`
   - **macOS / Linux**: `(cd skills && zip -r ../humanizer.zip humanizer)`
2. Open [gemini.google.com](https://gemini.google.com) in your browser.
3. In the sidebar, open **Customize → Skills** (or **More → Skills**).
4. Click **Create → Upload** and upload `humanizer.zip` (or the `skills/humanizer/` folder).
5. Review the imported skill metadata and save.
6. In any Gemini chat, invoke it with `/humanizer` or `@humanizer` (e.g., `/humanizer Rewrite this draft for an academic journal and preserve all citations`).

### Option B: Legacy Gems Interface (if shown on your account)

1. Open **Gem Manager → New Gem**.
2. Paste [`skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md) into **Instructions**.
3. Upload the 5 reference guides from `skills/humanizer/references/` under **Knowledge**.
4. Save and start chatting with your Humanizer Gem.

# Claude Code Plugin Integration

This repository is packaged as a valid **Claude Code Plugin** using the manifest at `.claude-plugin/plugin.json` and the canonical Agent Skill at [`skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md).

## How Discovery Works

Claude Code reads `.claude-plugin/plugin.json` from the plugin root and automatically discovers any skill under `skills/<skill-name>/SKILL.md`. No duplicate copies of the skill instructions are required.

## Installation Options

### Option 1: Install as a Claude Code Plugin (Recommended)

From your Claude Code workspace or CLI, register this repository as a local plugin directory (or from its GitHub repository URL once published):

```bash
claude plugin install /path/to/humanizer
```

### Option 2: Install as a Standalone Project or User Skill

Copy `skills/humanizer/` into your project or global Claude skills directory:

- **Project scope**: `.claude/skills/humanizer/`
- **User scope**: `~/.claude/skills/humanizer/`

Or use the provided cross-platform installer scripts:

- macOS / Linux: `./scripts/install.sh --claude`
- Windows (PowerShell): `.\scripts\install.ps1 -Claude`

## Optional Rust CLI Pairing

If you also install the `humanizer` Rust CLI (`cargo install --path .`), Claude Code can automatically invoke `humanizer analyze`, `humanizer academic`, and `humanizer check` locally without any API keys or Python runtime.

---

## Claude.ai (Web) & Claude Desktop

### Option A: Upload as a Custom Skill (ZIP)

1. Package the `skills/humanizer/` folder into a ZIP archive (zip the folder itself so `humanizer/SKILL.md` is inside):
   - **Windows (PowerShell)**: `Compress-Archive -Path .\skills\humanizer -DestinationPath .\humanizer.zip -Force`
   - **macOS / Linux**: `(cd skills && zip -r ../humanizer.zip humanizer)`
2. In **Claude.ai** (or Claude Desktop), open **Settings → Capabilities** and enable **Code execution and file creation**.
3. Open **Customize → Skills → `+` → Upload a skill**, select `humanizer.zip`, and toggle **humanizer** ON.
4. Start a new chat and ask Claude to humanize, simplify, or polish your text—Claude loads the skill automatically when relevant.

### Option B: Use in a Claude Project

1. Create a new **Project** in Claude.ai.
2. Paste [`skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md) into **Project Instructions**.
3. Upload the 5 guides from `skills/humanizer/references/` into **Project Knowledge**.

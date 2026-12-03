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

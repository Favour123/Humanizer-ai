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

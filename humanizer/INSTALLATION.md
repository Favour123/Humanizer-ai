# Installation Guide

Humanizer has **two independent installation surfaces**:

1. **The Agent Skill** (`skills/humanizer/SKILL.md` + `references/`) — pure Markdown instructions that work in compatible AI assistants without installing Rust.
2. **The Rust CLI** (`humanizer`) — an optional local binary for deterministic analysis, academic transformations, batch processing, and semantic-preservation verification.

---

## Part 1: Installing the Agent Skill

### Automated Installer Scripts

**macOS / Linux:**
```bash
chmod +x scripts/install.sh
./scripts/install.sh --all-skills
```

**Windows (PowerShell):**
```powershell
.\scripts\install.ps1 -AllSkills
```

Install into a specific project workspace instead of your user home directory:
```bash
./scripts/install.sh --claude --cursor --codex --project /path/to/your/repo
```
```powershell
.\scripts\install.ps1 -Claude -Cursor -Codex -Project C:\path\to\your\repo
```

### Platform-Specific Destinations

| Platform | User Global Path | Project Path | Manifest / Package |
| :--- | :--- | :--- | :--- |
| **Claude Code** | `~/.claude/skills/humanizer/` | `.claude/skills/humanizer/` | `.claude-plugin/plugin.json` |
| **Cursor** | `~/.cursor/skills/humanizer/` | `.cursor/skills/humanizer/` | `.cursor-plugin/plugin.json` + `.cursor/rules/humanizer.mdc` |
| **Gemini CLI** | `~/.gemini/skills/humanizer/` | `.gemini/skills/humanizer/` | `gemini-extension.json` (`gemini extensions link .`) |
| **Antigravity** | `~/.gemini/config/skills/humanizer/` | `.agents/skills/humanizer/` | Native `.agents/skills/` or `agy plugin install` |
| **OpenAI Codex** | `$CODEX_HOME/skills/humanizer/` | `.agents/skills/humanizer/` | Native Agent Skills discovery |
| **ChatGPT** | Upload `skills/humanizer/SKILL.md` & `references/*` | N/A | See `chatgpt-plugin/README.md` |

### Web Apps (Claude Web, Gemini Web & ChatGPT Web)

Create a portable `humanizer.zip` (preserving the `humanizer/` top-level folder):

```powershell
# Windows (PowerShell)
Compress-Archive -Path .\skills\humanizer -DestinationPath .\humanizer.zip -Force
```
```bash
# macOS / Linux
(cd skills && zip -r ../humanizer.zip humanizer)
```

- **Claude Web (`claude.ai`)**: Enable **Settings → Capabilities → Code execution and file creation**, then go to **Customize → Skills → `+` → Upload a skill**, upload `humanizer.zip`, and toggle it ON. (Alternatively, paste `SKILL.md` into a **Claude Project** and upload `references/*.md` to Project Knowledge.)
- **Gemini Web (`gemini.google.com`)**: Open **Customize → Skills → Create → Upload**, upload `humanizer.zip` (or the `skills/humanizer/` folder), and invoke with `/humanizer` or `@humanizer`. (Or use **Gem Manager** with `SKILL.md` in Instructions and `references/*.md` in Knowledge.)
- **ChatGPT Web (`chatgpt.com`)**: Use a **ChatGPT Project** (paste `SKILL.md` into Project Instructions + upload `references/*.md` to Project Files), a **Custom GPT** (`Instructions` + `Knowledge`), or upload `humanizer.zip` in **ChatGPT Skills** on supported plans.

---

## Part 2: Installing the Rust CLI

### Prerequisites

- **Stable Rust 1.80+** (`rustc` and `cargo` via [rustup.rs](https://rustup.rs)).
- **No Python runtime required.**
- **No LLM API keys required.**

### Build & Install from Source

```bash
cargo install --path . --locked
humanizer version
```

Or via the installer script:
```bash
./scripts/install.sh --cli
```
```powershell
.\scripts\install.ps1 -Cli
```

### OS-Specific Notes

#### Windows
- **MSVC toolchain (`x86_64-pc-windows-msvc`)**: Requires Visual Studio Build Tools with both the **C++ build tools** workload *and* the **Windows 10/11 SDK** installed (`kernel32.lib`).
- **Self-contained GNU toolchain (`x86_64-pc-windows-gnu`)**: If you do not have the Windows SDK installed, install Rust's self-contained MinGW toolchain instead:
  ```powershell
  rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
  cargo +stable-x86_64-pc-windows-gnu install --path . --locked
  ```

#### macOS
- Requires Xcode Command Line Tools (`xcode-select --install`).

#### Linux
- Requires a standard C linker (`cc` / `gcc` via `build-essential` on Debian/Ubuntu or `base-devel` on Arch).

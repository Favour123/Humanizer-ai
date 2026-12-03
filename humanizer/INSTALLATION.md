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

# Cursor Plugin & Skill Integration

Cursor supports both **Cursor Plugins** (`.cursor-plugin/plugin.json` + `skills/`) and **Cursor Rules** (`.cursor/rules/*.mdc`), as well as the open `.agents/skills/` standard.

## What Is Included

- `.cursor-plugin/plugin.json` — Native Cursor Plugin manifest referencing the canonical skill in [`skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md).
- `.cursor/rules/humanizer.mdc` — Optional intelligent Cursor rule (`alwaysApply: false`) that guides Cursor Agent to apply Humanizer principles when editing Markdown, documentation, or prose files.

## Installation Options

### Option 1: Install via Installer Script

- macOS / Linux: `./scripts/install.sh --cursor`
- Windows (PowerShell): `.\scripts\install.ps1 -Cursor`

### Option 2: Manual Installation

1. Copy `skills/humanizer/` to `.cursor/skills/humanizer/` (or `.agents/skills/humanizer/`) in your project, or `~/.cursor/skills/humanizer/` globally.
2. Optionally copy `.cursor/rules/humanizer.mdc` into your project's `.cursor/rules/` directory.

## Optional Rust CLI Pairing

Build and install the local Rust CLI (`cargo install --path .`) so Cursor's terminal agent can run `humanizer analyze` and `humanizer check` deterministically.

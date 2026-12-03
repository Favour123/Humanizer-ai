# Platform Integrations

Humanizer avoids duplicating skill logic across platforms. Every supported integration points to or packages the single canonical skill in [`skills/humanizer/SKILL.md`](../skills/humanizer/SKILL.md).

## Compatibility Matrix

| Platform | Integration Mechanism | Manifest / Location | Verified Support |
| :--- | :--- | :--- | :--- |
| **Claude Code** | Native Plugin + Skills | `.claude-plugin/plugin.json` + `skills/humanizer/SKILL.md` | Yes |
| **Claude Web (`claude.ai`)** | Custom Skill ZIP upload or Projects | `humanizer.zip` (`skills/humanizer/`) | Yes |
| **Cursor** | Native Plugin + Skills + `.mdc` Rule | `.cursor-plugin/plugin.json` + `.cursor/rules/humanizer.mdc` + `skills/humanizer/SKILL.md` | Yes |
| **Gemini CLI** | Native Extension + `/skills` | `gemini-extension.json` + `skills/humanizer/SKILL.md` | Yes |
| **Gemini Web (`gemini.google.com`)** | Skill folder/ZIP upload or Gems | `humanizer.zip` (`skills/humanizer/`) | Yes |
| **Antigravity** | `.agents/skills/` or `agy plugin install` | `skills/humanizer/SKILL.md` (compatible with `gemini-extension.json` / `.claude-plugin/plugin.json`) | Yes |
| **OpenAI Codex** | Open Agent Skills discovery | `.agents/skills/humanizer/SKILL.md` or `$CODEX_HOME/skills/humanizer/SKILL.md` | Yes |
| **ChatGPT Web (`chatgpt.com`)** | Projects, Custom GPT, or Skills upload | `skills/humanizer/SKILL.md` & `references/*.md` (no legacy plugin manifest) | Documented workflow |

---

## Packaging `humanizer.zip` for Web Platforms

Claude Web, Gemini Web, and ChatGPT Skills accept a ZIP archive containing the `humanizer/` directory (with `SKILL.md` and `references/` inside):

- **Windows (PowerShell)**:
  ```powershell
  Compress-Archive -Path .\skills\humanizer -DestinationPath .\humanizer.zip -Force
  ```
- **macOS / Linux**:
  ```bash
  (cd skills && zip -r ../humanizer.zip humanizer)
  ```

---

## 1. Claude Code & Claude Web (`claude.ai`)

- **Claude Code**:
  - Manifest: `.claude-plugin/plugin.json`
  - Discovery: Automatically discovers `skills/humanizer/SKILL.md` from the plugin root.
  - Standalone install: `./scripts/install.sh --claude` or `.\scripts\install.ps1 -Claude`.
- **Claude Web (`claude.ai`) & Claude Desktop**:
  - Enable **Settings → Capabilities → Code execution and file creation**.
  - Open **Customize → Skills → `+` → Upload a skill**, upload `humanizer.zip`, and toggle **humanizer** ON.
  - Or create a **Claude Project**, paste `skills/humanizer/SKILL.md` into **Project Instructions**, and upload `skills/humanizer/references/*.md` into **Project Knowledge**.

## 2. Cursor

- Manifest: `.cursor-plugin/plugin.json`
- Optional Intelligent Rule: `.cursor/rules/humanizer.mdc` (`alwaysApply: false`, scoped to prose/doc globs).
- Standalone install: `./scripts/install.sh --cursor` or `.\scripts\install.ps1 -Cursor`.

## 3. Gemini CLI & Gemini Web (`gemini.google.com`)

- **Gemini CLI**:
  - Manifest: `gemini-extension.json` at the repository root (see `gemini-plugin/README.md`).
  - Link locally: `gemini extensions link /path/to/humanizer`
  - Or install standalone skill: `./scripts/install.sh --gemini` / `.\scripts\install.ps1 -Gemini`.
- **Gemini Web (`gemini.google.com`)**:
  - Open the sidebar → **Customize → Skills** (or **More → Skills**) → **Create → Upload**, and upload `humanizer.zip` or `skills/humanizer/`.
  - Invoke in any chat with `/humanizer` or `@humanizer`.
  - If your account uses the legacy **Gems** UI, paste `skills/humanizer/SKILL.md` into Gem **Instructions** and attach `skills/humanizer/references/*.md` as **Knowledge**.

## 4. Antigravity

- Workspace discovery: copy `skills/humanizer/` to `.agents/skills/humanizer/`.
- Global discovery: `./scripts/install.sh --antigravity` or `.\scripts\install.ps1 -Antigravity` (installs to `~/.gemini/config/skills/humanizer/`).
- Plugin import: `agy plugin install` can also import the repository via `gemini-extension.json` or `.claude-plugin/plugin.json`.

## 5. OpenAI Codex

- Workspace discovery: `.agents/skills/humanizer/SKILL.md`.
- Global discovery: `./scripts/install.sh --codex` or `.\scripts\install.ps1 -Codex` (installs to `$CODEX_HOME/skills/humanizer/`).

## 6. ChatGPT Web (`chatgpt.com`)

Legacy ChatGPT Plugins (`.well-known/ai-plugin.json`) were retired by OpenAI. Rather than fabricating an unsupported manifest, `chatgpt-plugin/README.md` documents the three active web workflows:
- **ChatGPT Projects**: Paste `skills/humanizer/SKILL.md` into **Project Instructions** and upload `skills/humanizer/references/*.md` into **Project Files**.
- **Custom GPTs**: Paste `skills/humanizer/SKILL.md` into **Instructions** and upload `skills/humanizer/references/*.md` under **Knowledge**.
- **ChatGPT Skills** *(where enabled on your plan)*: Upload `humanizer.zip` or `SKILL.md` + `references/*.md` in Workspace/Skills settings.

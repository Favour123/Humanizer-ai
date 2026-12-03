#!/usr/bin/env bash
set -euo pipefail

# Cross-platform installer for the Humanizer Agent Skill and optional Rust CLI (macOS / Linux).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
SKILL_SRC="${REPO_ROOT}/skills/humanizer"

INSTALL_CLAUDE=false
INSTALL_CURSOR=false
INSTALL_GEMINI=false
INSTALL_ANTIGRAVITY=false
INSTALL_CODEX=false
INSTALL_CLI=false
PROJECT_DIR=""

usage() {
  cat <<EOF
Humanizer Installer (macOS / Linux)

Usage: ./scripts/install.sh [OPTIONS]

Skill targets (installs skills/humanizer/ without duplicating logic):
  --claude               Install into ~/.claude/skills/humanizer (or <project>/.claude/skills/humanizer)
  --cursor               Install into ~/.cursor/skills/humanizer (or <project>/.cursor/skills/humanizer)
  --gemini               Install into ~/.gemini/skills/humanizer (or <project>/.gemini/skills/humanizer)
  --antigravity          Install into ~/.gemini/config/skills/humanizer (or <project>/.agents/skills/humanizer)
  --codex                Install into \$CODEX_HOME/skills/humanizer (or <project>/.agents/skills/humanizer)
  --all-skills           Install skill for all supported agent platforms above
  --project <DIR>        Install into a project directory instead of user home
  --cli                  Build and install the Rust 'humanizer' CLI via cargo install
  -h, --help             Show this help message
EOF
}

if [[ $# -eq 0 ]]; then
  usage
  exit 0
fi

while [[ $# -gt 0 ]]; do
  case "$1" in
    --claude) INSTALL_CLAUDE=true ;;
    --cursor) INSTALL_CURSOR=true ;;
    --gemini) INSTALL_GEMINI=true ;;
    --antigravity) INSTALL_ANTIGRAVITY=true ;;
    --codex) INSTALL_CODEX=true ;;
    --all-skills)
      INSTALL_CLAUDE=true
      INSTALL_CURSOR=true
      INSTALL_GEMINI=true
      INSTALL_ANTIGRAVITY=true
      INSTALL_CODEX=true
      ;;
    --project)
      shift
      PROJECT_DIR="${1:-}"
      if [[ -z "${PROJECT_DIR}" ]]; then
        echo "Error: --project requires a directory path" >&2
        exit 1
      fi
      ;;
    --cli) INSTALL_CLI=true ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage
      exit 1
      ;;
  esac
  shift
done

install_skill_to() {
  local dest="$1"
  mkdir -p "$(dirname "${dest}")"
  rm -rf "${dest}"
  cp -R "${SKILL_SRC}" "${dest}"
  echo "Installed Humanizer skill to ${dest}"
}

if [[ -n "${PROJECT_DIR}" ]]; then
  ${INSTALL_CLAUDE} && install_skill_to "${PROJECT_DIR}/.claude/skills/humanizer"
  ${INSTALL_CURSOR} && install_skill_to "${PROJECT_DIR}/.cursor/skills/humanizer"
  ${INSTALL_GEMINI} && install_skill_to "${PROJECT_DIR}/.gemini/skills/humanizer"
  if ${INSTALL_ANTIGRAVITY} || ${INSTALL_CODEX}; then
    install_skill_to "${PROJECT_DIR}/.agents/skills/humanizer"
  fi
else
  ${INSTALL_CLAUDE} && install_skill_to "${HOME}/.claude/skills/humanizer"
  ${INSTALL_CURSOR} && install_skill_to "${HOME}/.cursor/skills/humanizer"
  ${INSTALL_GEMINI} && install_skill_to "${HOME}/.gemini/skills/humanizer"
  ${INSTALL_ANTIGRAVITY} && install_skill_to "${HOME}/.gemini/config/skills/humanizer"
  if ${INSTALL_CODEX}; then
    CODEX_BASE="${CODEX_HOME:-${HOME}/.codex}"
    install_skill_to "${CODEX_BASE}/skills/humanizer"
  fi
fi

if ${INSTALL_CLI}; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: cargo is not installed. Install Rust from https://rustup.rs first." >&2
    exit 1
  fi
  echo "Building and installing Rust CLI 'humanizer'..."
  cargo install --path "${REPO_ROOT}" --locked
  echo "Installed 'humanizer' CLI. Run 'humanizer version' to verify."
fi

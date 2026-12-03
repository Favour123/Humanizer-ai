pub mod commands;

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// Output serialization format for CLI commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
    Markdown,
}

#[derive(Debug, Parser)]
#[command(
    name = "humanizer",
    version,
    about = "Deterministic Rust text analysis, semantic preservation, and humanization CLI",
    long_about = "Humanizer analyzes writing characteristics, detects mechanical AI writing patterns, \
                  and applies configurable, meaning-preserving linguistic transformations without \
                  requiring external LLM API keys or Python."
)]
pub struct Cli {
    /// Path to a custom TOML configuration file (defaults to ./humanizer.toml if present).
    #[arg(long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Random seed for reproducible probabilistic academic transformations.
    #[arg(long, global = true)]
    pub seed: Option<u64>,

    /// Output format: text, json, or markdown.
    #[arg(short = 'f', long, global = true, value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,

    /// Increase diagnostic log verbosity (-v for info, -vv for debug).
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Analyze text and report writing patterns, readability, repetition, and suggestions.
    Analyze {
        /// Input file(s) or directory (reads stdin if omitted or '-').
        #[arg(value_name = "INPUT")]
        inputs: Vec<PathBuf>,

        /// Writing context profile (e.g., academic, professional, conversational, technical_docs).
        #[arg(short = 'c', long, default_value = "general")]
        context: String,

        /// Write analysis output to a file instead of stdout.
        #[arg(short = 'o', long, value_name = "FILE")]
        output: Option<PathBuf>,

        /// Recursively scan directories when directories are given as input.
        #[arg(short = 'r', long)]
        recursive: bool,

        /// Allow overwriting an existing --output file.
        #[arg(long)]
        force: bool,
    },

    /// Apply configured deterministic humanization transformations.
    Humanize {
        /// Input file(s) or directory (reads stdin if omitted or '-').
        #[arg(value_name = "INPUT")]
        inputs: Vec<PathBuf>,

        /// Target writing style / context (academic, professional, conversational, business, email, etc.).
        #[arg(short = 's', long, alias = "context", default_value = "general")]
        style: String,

        /// Output file path (or output directory for batch mode).
        #[arg(short = 'o', long, value_name = "PATH")]
        output: Option<PathBuf>,

        /// Process multiple files in parallel using Rayon.
        #[arg(long)]
        batch: bool,

        /// Recursively process directories (requires --output <DIR> or --in-place --force).
        #[arg(short = 'r', long)]
        recursive: bool,

        /// Modify input files in place (requires --force to prevent accidental overwrites).
        #[arg(long)]
        in_place: bool,

        /// Explicitly allow overwriting existing output files.
        #[arg(long)]
        force: bool,
    },

    /// Apply academic writing transformations (contraction expansion, optional transitions/passive/synonyms).
    Academic {
        /// Input file (reads stdin if omitted or '-').
        #[arg(value_name = "INPUT")]
        input: Option<PathBuf>,

        /// Output file path.
        #[arg(short = 'o', long, value_name = "FILE")]
        output: Option<PathBuf>,

        /// Enable logical academic transition insertion.
        #[arg(long)]
        add_transitions: Option<bool>,

        /// Enable conservative passive voice conversion.
        #[arg(long)]
        use_passive_voice: Option<bool>,

        /// Enable context-guarded academic synonym replacement.
        #[arg(long)]
        replace_synonyms: Option<bool>,

        /// Expand contractions (defaults to true in academic mode).
        #[arg(long)]
        expand_contractions: Option<bool>,

        /// Explicitly allow overwriting an existing --output file.
        #[arg(long)]
        force: bool,
    },

    /// Apply professional writing rules (clear, concise, direct workplace prose).
    Professional {
        /// Input file (reads stdin if omitted or '-').
        #[arg(value_name = "INPUT")]
        input: Option<PathBuf>,

        /// Output file path.
        #[arg(short = 'o', long, value_name = "FILE")]
        output: Option<PathBuf>,

        /// Explicitly allow overwriting an existing --output file.
        #[arg(long)]
        force: bool,
    },

    /// Apply conversational writing rules (natural, accessible prose).
    Conversational {
        /// Input file (reads stdin if omitted or '-').
        #[arg(value_name = "INPUT")]
        input: Option<PathBuf>,

        /// Output file path.
        #[arg(short = 'o', long, value_name = "FILE")]
        output: Option<PathBuf>,

        /// Explicitly allow overwriting an existing --output file.
        #[arg(long)]
        force: bool,
    },

    /// Run quality and semantic checks without modifying the input text.
    Check {
        /// Input file(s) or directory (reads stdin if omitted or '-').
        #[arg(value_name = "INPUT")]
        inputs: Vec<PathBuf>,

        /// Writing context used for evaluation thresholds.
        #[arg(short = 'c', long, default_value = "general")]
        context: String,

        /// Recursively check directories.
        #[arg(short = 'r', long)]
        recursive: bool,
    },

    /// Manage Humanizer configuration files.
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Display the current version and engine build details.
    Version,
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Generate a default humanizer.toml configuration file.
    Init {
        /// Destination path for the generated configuration file.
        #[arg(short = 'o', long, default_value = "humanizer.toml")]
        output: PathBuf,

        /// Overwrite existing configuration file if present.
        #[arg(long)]
        force: bool,
    },
    /// Validate an existing configuration file.
    Validate {
        /// Path to configuration file to validate.
        #[arg(default_value = "humanizer.toml")]
        path: PathBuf,
    },
}

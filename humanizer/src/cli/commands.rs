use crate::cli::{Cli, Commands, ConfigAction, OutputFormat};
use crate::config::{HumanizerConfig, WritingContext};
use crate::errors::{HumanizerError, Result};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use walkdir::WalkDir;

/// Execute a parsed CLI command.
pub fn run(cli: Cli) -> Result<()> {
    let mut cfg = HumanizerConfig::load_or_default(cli.config.as_deref())?;
    if let Some(seed) = cli.seed {
        cfg.general.seed = seed;
    }

    match cli.command {
        Commands::Version => {
            println!(
                "humanizer {} (Rust deterministic text analysis & humanization engine)",
                env!("CARGO_PKG_VERSION")
            );
            Ok(())
        }
        Commands::Config { action } => match action {
            ConfigAction::Init { output, force } => {
                write_output_file(&output, &HumanizerConfig::default_toml_template(), force)?;
                println!("Initialized default configuration at {}", output.display());
                Ok(())
            }
            ConfigAction::Validate { path } => {
                let loaded = HumanizerConfig::load_from_path(&path)?;
                match cli.format {
                    OutputFormat::Json => {
                        let json = serde_json::to_string_pretty(&loaded)
                            .map_err(|e| HumanizerError::Serialization(e.to_string()))?;
                        println!("{json}");
                    }
                    OutputFormat::Text | OutputFormat::Markdown => {
                        println!("Configuration '{}' is valid.", path.display());
                    }
                }
                Ok(())
            }
        },
        Commands::Analyze {
            inputs,
            context,
            output,
            recursive,
            force,
        } => {
            let ctx = WritingContext::from_str(&context)?;
            let sources = resolve_inputs(&inputs, recursive)?;
            let mut results = Vec::with_capacity(sources.len());
            for (label, text) in sources {
                let report = crate::analyzer::analyze_text(&text, ctx, &cfg);
                results.push((label, report));
            }
            let rendered = render_analysis_reports(&results, cli.format)?;
            emit_output(&rendered, output.as_deref(), force)
        }
        Commands::Humanize {
            inputs,
            style,
            output,
            batch,
            recursive,
            in_place,
            force,
        } => {
            let ctx = WritingContext::from_str(&style)?;
            if in_place && !force {
                let target = inputs
                    .first()
                    .cloned()
                    .unwrap_or_else(|| PathBuf::from("<input>"));
                return Err(HumanizerError::RefuseOverwrite { path: target });
            }

            if batch || recursive || inputs.len() > 1 {
                let files = collect_input_files(&inputs, recursive)?;
                let processed = crate::humanizer::humanize_batch_files(&files, ctx, &cfg)?;
                if in_place {
                    for (path, outcome) in processed {
                        write_output_file(&path, &outcome.output, true)?;
                    }
                    return Ok(());
                }
                if let Some(out_dir) = output {
                    fs::create_dir_all(&out_dir).map_err(|source| HumanizerError::IoPath {
                        path: out_dir.clone(),
                        source,
                    })?;
                    for (path, outcome) in processed {
                        let file_name = path
                            .file_name()
                            .unwrap_or_else(|| std::ffi::OsStr::new("output.txt"));
                        let dest = out_dir.join(file_name);
                        write_output_file(&dest, &outcome.output, force)?;
                    }
                    return Ok(());
                }
                let rendered = render_batch_humanization(&processed, cli.format)?;
                emit_output(&rendered, None, force)
            } else {
                let input_opt = inputs.first().map(|p| p.as_path());
                let (label, text) = read_single_input(input_opt)?;
                let outcome = crate::humanizer::humanize_text(&text, ctx, &cfg)?;
                if in_place {
                    if let Some(p) = input_opt {
                        if p != Path::new("-") {
                            write_output_file(p, &outcome.output, true)?;
                            return Ok(());
                        }
                    }
                }
                let rendered = render_humanization(&label, &outcome, cli.format)?;
                emit_output(&rendered, output.as_deref(), force)
            }
        }
        Commands::Academic {
            input,
            output,
            add_transitions,
            use_passive_voice,
            replace_synonyms,
            expand_contractions,
            force,
        } => {
            if let Some(v) = expand_contractions {
                cfg.academic.expand_contractions = v;
            }
            if let Some(v) = add_transitions {
                cfg.academic.add_transitions = v;
            }
            if let Some(v) = use_passive_voice {
                cfg.academic.use_passive_voice = v;
            }
            if let Some(v) = replace_synonyms {
                cfg.academic.replace_synonyms = v;
            }
            let (label, text) = read_single_input(input.as_deref())?;
            let outcome = crate::humanizer::humanize_text(&text, WritingContext::Academic, &cfg)?;
            let rendered = render_humanization(&label, &outcome, cli.format)?;
            emit_output(&rendered, output.as_deref(), force)
        }
        Commands::Professional {
            input,
            output,
            force,
        } => {
            let (label, text) = read_single_input(input.as_deref())?;
            let outcome =
                crate::humanizer::humanize_text(&text, WritingContext::Professional, &cfg)?;
            let rendered = render_humanization(&label, &outcome, cli.format)?;
            emit_output(&rendered, output.as_deref(), force)
        }
        Commands::Conversational {
            input,
            output,
            force,
        } => {
            let (label, text) = read_single_input(input.as_deref())?;
            let outcome =
                crate::humanizer::humanize_text(&text, WritingContext::Conversational, &cfg)?;
            let rendered = render_humanization(&label, &outcome, cli.format)?;
            emit_output(&rendered, output.as_deref(), force)
        }
        Commands::Check {
            inputs,
            context,
            recursive,
        } => {
            let ctx = WritingContext::from_str(&context)?;
            let sources = resolve_inputs(&inputs, recursive)?;
            let mut reports = Vec::with_capacity(sources.len());
            for (label, text) in sources {
                let eval = crate::evaluator::evaluate_text(&text, None, ctx, &cfg);
                reports.push((label, eval));
            }
            let rendered = render_quality_reports(&reports, cli.format)?;
            emit_output(&rendered, None, false)
        }
    }
}

pub fn read_single_input(path: Option<&Path>) -> Result<(String, String)> {
    match path {
        None => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            Ok(("<stdin>".to_string(), buf))
        }
        Some(p) if p == Path::new("-") => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            Ok(("<stdin>".to_string(), buf))
        }
        Some(p) => {
            let content = fs::read_to_string(p).map_err(|source| HumanizerError::IoPath {
                path: p.to_path_buf(),
                source,
            })?;
            Ok((p.display().to_string(), content))
        }
    }
}

pub fn collect_input_files(inputs: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in inputs {
        if path.is_dir() {
            if !recursive {
                return Err(HumanizerError::ConfigValidation(format!(
                    "'{}' is a directory; pass --recursive to process directories",
                    path.display()
                )));
            }
            for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                let p = entry.path();
                if p.is_file() && is_supported_text_file(p) {
                    files.push(p.to_path_buf());
                }
            }
        } else {
            files.push(path.clone());
        }
    }
    Ok(files)
}

fn is_supported_text_file(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => matches!(
            ext.to_ascii_lowercase().as_str(),
            "txt" | "md" | "markdown" | "rst" | "tex" | "org" | "adoc"
        ),
        None => false,
    }
}

fn resolve_inputs(inputs: &[PathBuf], recursive: bool) -> Result<Vec<(String, String)>> {
    if inputs.is_empty() {
        return Ok(vec![read_single_input(None)?]);
    }
    if inputs.len() == 1 && inputs[0] == Path::new("-") {
        return Ok(vec![read_single_input(Some(Path::new("-")))?]);
    }
    let files = collect_input_files(inputs, recursive)?;
    let mut out = Vec::with_capacity(files.len());
    for file in files {
        let content = fs::read_to_string(&file).map_err(|source| HumanizerError::IoPath {
            path: file.clone(),
            source,
        })?;
        out.push((file.display().to_string(), content));
    }
    Ok(out)
}

pub fn write_output_file(path: &Path, content: &str, force: bool) -> Result<()> {
    if path.exists() && !force {
        return Err(HumanizerError::RefuseOverwrite {
            path: path.to_path_buf(),
        });
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| HumanizerError::IoPath {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    fs::write(path, content).map_err(|source| HumanizerError::IoPath {
        path: path.to_path_buf(),
        source,
    })
}

fn emit_output(content: &str, output: Option<&Path>, force: bool) -> Result<()> {
    if let Some(path) = output {
        write_output_file(path, content, force)
    } else {
        let mut stdout = io::stdout().lock();
        stdout.write_all(content.as_bytes())?;
        if !content.ends_with('\n') {
            stdout.write_all(b"\n")?;
        }
        Ok(())
    }
}

fn render_analysis_reports(
    reports: &[(String, crate::analyzer::AnalysisReport)],
    format: OutputFormat,
) -> Result<String> {
    match format {
        OutputFormat::Json => {
            if reports.len() == 1 {
                serde_json::to_string_pretty(&reports[0].1)
                    .map_err(|e| HumanizerError::Serialization(e.to_string()))
            } else {
                let items: Vec<_> = reports
                    .iter()
                    .map(|(source, report)| serde_json::json!({ "source": source, "report": report }))
                    .collect();
                serde_json::to_string_pretty(&items)
                    .map_err(|e| HumanizerError::Serialization(e.to_string()))
            }
        }
        OutputFormat::Markdown => {
            let mut out = String::new();
            for (source, report) in reports {
                out.push_str(&report.to_markdown(source));
                out.push('\n');
            }
            Ok(out)
        }
        OutputFormat::Text => {
            let mut out = String::new();
            for (source, report) in reports {
                out.push_str(&report.to_plain_text(source));
                out.push('\n');
            }
            Ok(out)
        }
    }
}

fn render_humanization(
    source: &str,
    outcome: &crate::humanizer::HumanizationOutcome,
    format: OutputFormat,
) -> Result<String> {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(outcome)
            .map_err(|e| HumanizerError::Serialization(e.to_string())),
        OutputFormat::Markdown => Ok(outcome.to_markdown(source)),
        OutputFormat::Text => Ok(outcome.output.clone()),
    }
}

fn render_batch_humanization(
    outcomes: &[(PathBuf, crate::humanizer::HumanizationOutcome)],
    format: OutputFormat,
) -> Result<String> {
    match format {
        OutputFormat::Json => {
            let items: Vec<_> = outcomes
                .iter()
                .map(|(p, o)| serde_json::json!({ "file": p.display().to_string(), "result": o }))
                .collect();
            serde_json::to_string_pretty(&items)
                .map_err(|e| HumanizerError::Serialization(e.to_string()))
        }
        OutputFormat::Markdown => {
            let mut out = String::new();
            for (p, o) in outcomes {
                out.push_str(&o.to_markdown(&p.display().to_string()));
                out.push('\n');
            }
            Ok(out)
        }
        OutputFormat::Text => {
            let mut out = String::new();
            for (p, o) in outcomes {
                out.push_str(&format!("=== {} ===\n{}\n", p.display(), o.output));
            }
            Ok(out)
        }
    }
}

fn render_quality_reports(
    reports: &[(String, crate::evaluator::QualityReport)],
    format: OutputFormat,
) -> Result<String> {
    match format {
        OutputFormat::Json => {
            if reports.len() == 1 {
                serde_json::to_string_pretty(&reports[0].1)
                    .map_err(|e| HumanizerError::Serialization(e.to_string()))
            } else {
                let items: Vec<_> = reports
                    .iter()
                    .map(|(source, report)| serde_json::json!({ "source": source, "report": report }))
                    .collect();
                serde_json::to_string_pretty(&items)
                    .map_err(|e| HumanizerError::Serialization(e.to_string()))
            }
        }
        OutputFormat::Markdown => {
            let mut out = String::new();
            for (source, report) in reports {
                out.push_str(&report.to_markdown(source));
                out.push('\n');
            }
            Ok(out)
        }
        OutputFormat::Text => {
            let mut out = String::new();
            for (source, report) in reports {
                out.push_str(&report.to_plain_text(source));
                out.push('\n');
            }
            Ok(out)
        }
    }
}

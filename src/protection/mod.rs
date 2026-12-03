use crate::config::HumanizerConfig;
use crate::errors::{HumanizerError, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// Category of a protected span that must not be altered by linguistic transformations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtectedKind {
    FencedCode,
    InlineCode,
    MathBlock,
    InlineMath,
    Url,
    Email,
    Citation,
    Quote,
    NumericOrDate,
    TechnicalTerm,
}

/// A single masked span captured prior to transformation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectedSpan {
    pub id: usize,
    pub sentinel: String,
    pub original: String,
    pub kind: ProtectedKind,
}

/// Text with protected segments replaced by unique sentinels.
#[derive(Debug, Clone)]
pub struct MaskedText {
    pub text: String,
    pub spans: Vec<ProtectedSpan>,
}

/// Result of verifying that factual and structural invariants survived transformation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticInvariantReport {
    pub passed: bool,
    pub checked_numbers: usize,
    pub checked_citations: usize,
    pub checked_urls: usize,
    pub checked_code_blocks: usize,
    pub checked_quotes: usize,
    pub checked_technical_terms: usize,
    pub violations: Vec<String>,
}

static RE_FENCED_CODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)(```[^\n]*\n.*?```|~~~[^\n]*\n.*?~~~)").unwrap());
static RE_INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]+`").unwrap());
static RE_DISPLAY_MATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\$\$.*?\$\$").unwrap());
static RE_INLINE_MATH: LazyLock<Regex> = LazyLock::new(|| {
    // Match LaTeX inline math ($x + y = z$, $\alpha > 0$) while avoiding plain currency ($100).
    Regex::new(r"\$(?:\\[A-Za-z]+|[^$\n0-9][^$\n]*?[=+\-*/^_\\<>][^$\n]*?)\$").unwrap()
});
static RE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b(?:https?://|ftp://|www\.)[^\s<>()\[\]"'`]+"#).unwrap()
});
static RE_EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b").unwrap()
});
static RE_CITATION: LazyLock<Regex> = LazyLock::new(|| {
    // Matches academic parenthetical citations like (Smith, 2020), (Smith et al., 2020; Doe & Lee, 2021, p. 14),
    // numeric bracketed references like [1], [1, 2, 5-8], Pandoc [@smith2020], and LaTeX \cite{...}.
    Regex::new(
        r"(?:\\cite[a-z]*\{[^}]+\}|\([A-Z][A-Za-z'\-]+(?:\s+(?:et\s+al\.|&|and)\s+[A-Z][A-Za-z'\-]+|\s+et\s+al\.)?,\s*(?:19|20)\d{2}[a-z]?(?:,\s*pp?\.\s*\d+(?:[-–]\d+)?)?(?:;\s*[A-Z][A-Za-z'\-]+(?:\s+(?:et\s+al\.|&|and)\s+[A-Z][A-Za-z'\-]+|\s+et\s+al\.)?,\s*(?:19|20)\d{2}[a-z]?(?:,\s*pp?\.\s*\d+(?:[-–]\d+)?)?)*\)|\[(?:\d+(?:\s*[-–,]\s*\d+)*|@[A-Za-z0-9_:\-]+(?:;\s*@[A-Za-z0-9_:\-]+)*)\])",
    )
    .unwrap()
});
static RE_DOUBLE_QUOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"("[^"\n]{2,}"|“[^”\n]{2,}”)"#).unwrap());
static RE_NUMERIC_OR_DATE: LazyLock<Regex> = LazyLock::new(|| {
    // Matches ISO dates, currency values, percentages, p-values, scientific notation, and numbers with decimals/commas.
    Regex::new(
        r"(?:\b\d{4}-\d{2}-\d{2}\b|(?:[$€£¥])\s?\d[\d,]*(?:\.\d+)?(?:\s?(?:million|billion|thousand|M|B|K))?|\bp\s*[<>=≤≥]\s*0?\.\d+\b|\b[nN]\s*=\s*\d[\d,]*\b|\b\d[\d,]*(?:\.\d+)?%|\b\d+(?:\.\d+)?[eE][+-]?\d+\b|\b\d[\d,]*(?:\.\d+)?\b)",
    )
    .unwrap()
});
static RE_CAMEL_OR_SNAKE_IDENT: LazyLock<Regex> = LazyLock::new(|| {
    // Protect programming/technical identifiers like HashMap, PostgreSQL, snake_case_var, RFC9110.
    Regex::new(r"\b(?:[a-z]+_[a-z0-9_]+|[A-Z][a-z]+[A-Z][A-Za-z0-9]*|[A-Z]{2,}[0-9]+[A-Za-z0-9\-]*)\b")
        .unwrap()
});

/// Built-in domain-specific technical, scientific, legal, and financial terms protected by default.
pub const BUILTIN_TECHNICAL_TERMS: &[&str] = &[
    "API",
    "APIs",
    "HTTP",
    "HTTPS",
    "JSON",
    "YAML",
    "TOML",
    "SQL",
    "NoSQL",
    "GraphQL",
    "gRPC",
    "REST",
    "OAuth",
    "JWT",
    "TLS",
    "SSL",
    "TCP",
    "UDP",
    "DNS",
    "CPU",
    "GPU",
    "TPU",
    "RAM",
    "ONNX",
    "CUDA",
    "WebAssembly",
    "WASM",
    "Rust",
    "Python",
    "TypeScript",
    "JavaScript",
    "Kubernetes",
    "Docker",
    "PostgreSQL",
    "Redis",
    "Linux",
    "macOS",
    "Windows",
    "DNA",
    "RNA",
    "mRNA",
    "CRISPR",
    "COVID-19",
    "MRI",
    "fMRI",
    "ANOVA",
    "GDP",
    "EBITDA",
    "ROI",
    "KPI",
    "SLA",
    "GDPR",
    "HIPAA",
    "SOC 2",
    "ISO 27001",
    "null hypothesis",
    "confidence interval",
    "p-value",
    "standard deviation",
    "statistically significant",
    "force majeure",
    "indemnification",
    "fiduciary",
    "habeas corpus",
    "machine learning",
    "neural network",
    "gradient descent",
];

/// Mask protected spans in `input` according to `config`.
pub fn mask_protected(input: &str, config: &HumanizerConfig) -> MaskedText {
    let mut candidates: Vec<(usize, usize, ProtectedKind)> = Vec::new();

    if config.general.preserve_formatting {
        collect_matches(&RE_FENCED_CODE, input, ProtectedKind::FencedCode, &mut candidates);
        collect_matches(&RE_INLINE_CODE, input, ProtectedKind::InlineCode, &mut candidates);
    }

    collect_matches(&RE_DISPLAY_MATH, input, ProtectedKind::MathBlock, &mut candidates);
    collect_matches(&RE_INLINE_MATH, input, ProtectedKind::InlineMath, &mut candidates);
    collect_matches(&RE_URL, input, ProtectedKind::Url, &mut candidates);
    collect_matches(&RE_EMAIL, input, ProtectedKind::Email, &mut candidates);

    if config.general.preserve_citations {
        collect_matches(&RE_CITATION, input, ProtectedKind::Citation, &mut candidates);
    }

    if config.general.preserve_quotes {
        collect_matches(&RE_DOUBLE_QUOTE, input, ProtectedKind::Quote, &mut candidates);
    }

    if config.general.preserve_meaning {
        collect_matches(
            &RE_NUMERIC_OR_DATE,
            input,
            ProtectedKind::NumericOrDate,
            &mut candidates,
        );
    }

    if config.general.preserve_technical_terms {
        collect_matches(
            &RE_CAMEL_OR_SNAKE_IDENT,
            input,
            ProtectedKind::TechnicalTerm,
            &mut candidates,
        );
        collect_literal_terms(input, BUILTIN_TECHNICAL_TERMS, &mut candidates);
        if !config.general.protected_terms.is_empty() {
            let refs: Vec<&str> = config
                .general
                .protected_terms
                .iter()
                .map(String::as_str)
                .collect();
            collect_literal_terms(input, &refs, &mut candidates);
        }
    }

    // Sort by start ascending, then length descending so outer/longer spans win.
    candidates.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| (b.1 - b.0).cmp(&(a.1 - a.0))));

    // Greedily filter overlapping spans.
    let mut accepted: Vec<(usize, usize, ProtectedKind)> = Vec::new();
    let mut last_end = 0usize;
    for (start, end, kind) in candidates {
        if start >= last_end && end > start {
            accepted.push((start, end, kind));
            last_end = end;
        }
    }

    let mut out = String::with_capacity(input.len());
    let mut spans = Vec::with_capacity(accepted.len());
    let mut cursor = 0usize;

    for (idx, (start, end, kind)) in accepted.into_iter().enumerate() {
        out.push_str(&input[cursor..start]);
        let sentinel = format!("⟪HPROT_{idx}⟫");
        out.push_str(&sentinel);
        spans.push(ProtectedSpan {
            id: idx,
            sentinel,
            original: input[start..end].to_string(),
            kind,
        });
        cursor = end;
    }
    out.push_str(&input[cursor..]);

    MaskedText { text: out, spans }
}

/// Restore all protected spans from a masked text string.
pub fn unmask_protected(masked_text: &str, spans: &[ProtectedSpan]) -> Result<String> {
    let mut out = masked_text.to_string();
    let mut restored = 0usize;

    for span in spans {
        if out.contains(&span.sentinel) {
            out = out.replacen(&span.sentinel, &span.original, 1);
            restored += 1;
        }
    }

    if restored != spans.len() {
        return Err(HumanizerError::ProtectionMismatch {
            expected: spans.len(),
            actual: restored,
        });
    }

    Ok(out)
}

/// Verify that critical factual and structural elements in `original` are preserved in `transformed`.
pub fn verify_semantic_preservation(
    original: &str,
    transformed: &str,
    config: &HumanizerConfig,
) -> SemanticInvariantReport {
    let mut violations = Vec::new();

    let orig_code = extract_set(&RE_FENCED_CODE, original)
        .into_iter()
        .chain(extract_set(&RE_INLINE_CODE, original))
        .collect::<Vec<_>>();
    let mut checked_code = 0;
    if config.general.preserve_formatting {
        for code in &orig_code {
            checked_code += 1;
            if !transformed.contains(code) {
                violations.push(format!("Code span missing after transformation: {code}"));
            }
        }
    }

    let orig_urls = extract_set(&RE_URL, original);
    for url in &orig_urls {
        if !transformed.contains(url) {
            violations.push(format!("URL missing after transformation: {url}"));
        }
    }

    let orig_citations = extract_set(&RE_CITATION, original);
    let mut checked_citations = 0;
    if config.general.preserve_citations {
        for cite in &orig_citations {
            checked_citations += 1;
            if !transformed.contains(cite) {
                violations.push(format!("Citation missing after transformation: {cite}"));
            }
        }
    }

    let orig_quotes = extract_set(&RE_DOUBLE_QUOTE, original);
    let mut checked_quotes = 0;
    if config.general.preserve_quotes {
        for q in &orig_quotes {
            checked_quotes += 1;
            if !transformed.contains(q) {
                violations.push(format!("Quoted statement modified or removed: {q}"));
            }
        }
    }

    let orig_nums = extract_set(&RE_NUMERIC_OR_DATE, original);
    let mut checked_numbers = 0;
    if config.general.preserve_meaning {
        for num in &orig_nums {
            checked_numbers += 1;
            if !transformed.contains(num) {
                violations.push(format!("Numeric/date value missing after transformation: {num}"));
            }
        }
    }

    let mut checked_terms = 0;
    if config.general.preserve_technical_terms {
        for term in &config.general.protected_terms {
            if !term.is_empty() && original.contains(term) {
                checked_terms += 1;
                if !transformed.contains(term) {
                    violations.push(format!(
                        "Protected technical term missing after transformation: {term}"
                    ));
                }
            }
        }
    }

    SemanticInvariantReport {
        passed: violations.is_empty(),
        checked_numbers,
        checked_citations,
        checked_urls: orig_urls.len(),
        checked_code_blocks: checked_code,
        checked_quotes,
        checked_technical_terms: checked_terms,
        violations,
    }
}

/// Returns true if a token contains a protection sentinel and must not be modified.
pub fn is_sentinel(token: &str) -> bool {
    token.contains("⟪HPROT_") && token.contains('⟫')
}

fn collect_matches(
    re: &Regex,
    text: &str,
    kind: ProtectedKind,
    out: &mut Vec<(usize, usize, ProtectedKind)>,
) {
    for m in re.find_iter(text) {
        out.push((m.start(), m.end(), kind));
    }
}

fn collect_literal_terms(
    text: &str,
    terms: &[&str],
    out: &mut Vec<(usize, usize, ProtectedKind)>,
) {
    let bytes = text.as_bytes();
    for &term in terms {
        if term.is_empty() {
            continue;
        }
        let mut search_from = 0usize;
        while let Some(rel) = text[search_from..].find(term) {
            let start = search_from + rel;
            let end = start + term.len();
            let left_ok = start == 0 || !is_word_byte(bytes[start - 1]);
            let right_ok = end == bytes.len() || !is_word_byte(bytes[end]);
            if left_ok && right_ok {
                out.push((start, end, ProtectedKind::TechnicalTerm));
            }
            search_from = start + term.len();
        }
    }
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn extract_set(re: &Regex, text: &str) -> Vec<String> {
    let mut set = BTreeSet::new();
    for m in re.find_iter(text) {
        set.insert(m.as_str().to_string());
    }
    set.into_iter().collect()
}

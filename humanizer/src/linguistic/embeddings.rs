use crate::errors::{HumanizerError, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Replaceable embedding provider abstraction for semantic similarity scoring.
///
/// Implementations must be completely offline-capable without requiring external LLM API keys.
pub trait EmbeddingProvider: Send + Sync {
    /// Human-readable name of the provider (e.g. "offline-lexical-v1", "onnx-minilm").
    fn name(&self) -> &str;

    /// Compute a dense L2-normalized embedding vector for `text`.
    fn embed(&self, text: &str) -> Result<Vec<f32>>;

    /// Compute cosine similarity in `[0.0, 1.0]` between two texts.
    fn similarity(&self, a: &str, b: &str) -> Result<f64> {
        let va = self.embed(a)?;
        let vb = self.embed(b)?;
        Ok(cosine_similarity(&va, &vb).clamp(0.0, 1.0))
    }
}

/// Offline, zero-dependency semantic similarity provider combining:
/// 1. Curated semantic-field concept dimensions (for domain/register coherence),
/// 2. Hashed character n-gram & word-token projection vectors, and
/// 3. Normalized lexical overlap (`strsim::jaro_winkler`).
///
/// This guarantees deterministic, fast, Python-free operation out of the box, while allowing
/// callers to swap in an `OnnxEmbeddingProvider` when local `.onnx` sentence-transformer weights
/// are installed.
#[derive(Debug, Clone)]
pub struct LexicalSimilarityProvider {
    dims: usize,
    concept_map: HashMap<&'static str, usize>,
}

impl Default for LexicalSimilarityProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl LexicalSimilarityProvider {
    pub fn new() -> Self {
        let mut concept_map = HashMap::new();
        let clusters: &[&[&str]] = &[
            // 0: research / analysis
            &[
                "analyze", "analyse", "examine", "investigate", "evaluate", "assess", "study",
                "inspect", "explore", "review", "measure", "quantify", "research", "analysis",
                "study", "investigation", "evaluation", "assessment",
            ],
            // 1: show / demonstrate
            &[
                "show", "demonstrate", "indicate", "reveal", "illustrate", "confirm", "prove",
                "suggest", "highlight", "display", "present", "depict", "evidence", "finding",
                "findings", "result", "results", "outcome", "outcomes",
            ],
            // 2: use / apply
            &[
                "use", "utilize", "employ", "apply", "adopt", "implement", "operate", "leverage",
                "method", "methodology", "approach", "technique", "procedure", "framework",
            ],
            // 3: make / build / create
            &[
                "make", "create", "build", "construct", "develop", "produce", "generate", "form",
                "design", "establish", "formulate", "prepare", "compose",
            ],
            // 4: change / improve / reduce
            &[
                "change", "modify", "alter", "adjust", "adapt", "transform", "improve", "enhance",
                "refine", "strengthen", "increase", "raise", "expand", "reduce", "decrease",
                "lower", "minimize", "limit", "mitigate",
            ],
            // 5: importance / magnitude
            &[
                "important", "significant", "substantial", "major", "notable", "considerable",
                "meaningful", "essential", "critical", "central", "primary", "key", "large",
                "great", "big", "high", "strong", "clear", "evident", "apparent",
            ],
            // 6: speed / efficiency / difficulty
            &[
                "fast", "quick", "rapid", "swift", "efficient", "effective", "reliable", "stable",
                "consistent", "accurate", "precise", "simple", "plain", "clear", "direct",
                "complex", "complicated", "difficult", "challenging", "hard",
            ],
            // 7: communication / writing
            &[
                "explain", "describe", "clarify", "state", "report", "summarize", "outline",
                "discuss", "argue", "propose", "recommend", "suggest", "claim", "note", "observe",
            ],
            // 8: frequency / degree adverbs
            &[
                "often", "frequently", "commonly", "typically", "usually", "generally", "largely",
                "mostly", "primarily", "mainly", "especially", "particularly", "specifically",
                "notably", "significantly", "substantially", "considerably", "markedly",
                "clearly", "evidently", "effectively", "efficiently", "rapidly", "quickly",
            ],
            // 9: problem / solution / goal
            &[
                "problem", "issue", "challenge", "difficulty", "limitation", "constraint",
                "obstacle", "solution", "remedy", "resolution", "goal", "objective", "aim",
                "purpose", "target", "benefit", "advantage", "impact", "effect", "consequence",
            ],
        ];

        for (cluster_id, words) in clusters.iter().enumerate() {
            for &w in *words {
                concept_map.insert(w, cluster_id);
            }
        }

        Self {
            dims: 128,
            concept_map,
        }
    }

    fn hash_bucket(s: &str, offset: usize, width: usize) -> usize {
        let mut h: u64 = 14695981039346656037;
        for b in s.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(1099511628211);
        }
        offset + (h as usize % width)
    }
}

impl EmbeddingProvider for LexicalSimilarityProvider {
    fn name(&self) -> &str {
        "offline-lexical-v1"
    }

    fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let mut vec = vec![0.0f32; self.dims];
        let lower = text.to_ascii_lowercase();

        for word in lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
            // Semantic concept dimension (high weight for synonym cluster alignment).
            if let Some(&cid) = self.concept_map.get(word) {
                vec[cid] += 3.0;
            }
            // Exact token hashed dimension.
            let w_idx = Self::hash_bucket(word, 16, 56);
            vec[w_idx] += 1.0;

            // Character 3-grams for morphological similarity.
            let chars: Vec<char> = word.chars().collect();
            if chars.len() >= 3 {
                for tri in chars.windows(3) {
                    let s: String = tri.iter().collect();
                    let g_idx = Self::hash_bucket(&s, 72, 56);
                    vec[g_idx] += 0.35;
                }
            }
        }

        normalize_l2(&mut vec);
        Ok(vec)
    }

    fn similarity(&self, a: &str, b: &str) -> Result<f64> {
        let va = self.embed(a)?;
        let vb = self.embed(b)?;
        let cos = cosine_similarity(&va, &vb);
        let jw = strsim::jaro_winkler(&a.to_ascii_lowercase(), &b.to_ascii_lowercase());
        Ok((0.75 * cos + 0.25 * jw).clamp(0.0, 1.0))
    }
}

/// Optional local ONNX embedding provider descriptor.
///
/// Keeps the default binary lightweight and 100% pure Rust without requiring Python or
/// system ONNX Runtime libraries at build time. When a user provides a local ONNX sentence
/// encoder model and builds with `--features onnx`, this adapter point can load the model.
#[derive(Debug, Clone)]
pub struct OnnxEmbeddingProvider {
    model_path: PathBuf,
}

impl OnnxEmbeddingProvider {
    pub fn from_model_path(path: impl AsRef<Path>) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        if !path_buf.exists() {
            return Err(HumanizerError::Embedding(format!(
                "ONNX model file not found at '{}'",
                path_buf.display()
            )));
        }
        Ok(Self {
            model_path: path_buf,
        })
    }

    pub fn model_path(&self) -> &Path {
        &self.model_path
    }
}

impl EmbeddingProvider for OnnxEmbeddingProvider {
    fn name(&self) -> &str {
        "onnx-local-adapter"
    }

    fn embed(&self, _text: &str) -> Result<Vec<f32>> {
        Err(HumanizerError::Embedding(format!(
            "ONNX runtime inference for '{}' requires compiling with native onnxruntime bindings; \
             falling back to offline-lexical-v1 is recommended for portable pure-Rust execution",
            self.model_path.display()
        )))
    }
}

pub fn normalize_l2(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-8 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let dot: f64 = a
        .iter()
        .zip(b.iter())
        .map(|(&x, &y)| (x as f64) * (y as f64))
        .sum();
    let na: f64 = a.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>().sqrt();
    let nb: f64 = b.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>().sqrt();
    if na <= 1e-12 || nb <= 1e-12 {
        return 0.0;
    }
    (dot / (na * nb)).clamp(0.0, 1.0)
}

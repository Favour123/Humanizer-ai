# CLI Usage Guide

The `humanizer` CLI runs completely locally in Rust without requiring Python or external API keys.

## Global Options

| Flag | Description |
| :--- | :--- |
| `--config <FILE>` | Load a custom TOML config (defaults to `./humanizer.toml` if present). |
| `--seed <U64>` | Override the random seed for reproducible probabilistic academic transforms. |
| `-f, --format <text\|json\|markdown>` | Control output serialization (default: `text`). |
| `-v, -vv` | Increase diagnostic logging verbosity to `stderr`. |

## Commands

### `humanizer analyze`
Inspect writing characteristics, patterns, repetition, readability, and sentence-length distribution without modifying the input.

```bash
humanizer analyze examples/professional-input.md --context professional
humanizer analyze article.md --format json
cat draft.txt | humanizer analyze --context blog --format markdown
humanizer analyze ./docs --recursive --context technical_docs --format json
```

### `humanizer humanize`
Apply deterministic, meaning-preserving transformations for any of the 13 writing contexts:
`academic`, `professional`, `conversational`, `business`, `email`, `job_application`, `linkedin`, `blog`, `technical_docs`, `research`, `social_media`, `creative`, `general`.

```bash
humanizer humanize input.txt --style professional --seed 42
humanizer humanize input.md --style email --output clean.md
humanizer humanize ./drafts --recursive --batch --style blog --output ./cleaned
```

**Overwrite Safety:** Writing to an existing `--output` file or using `--in-place` requires an explicit `--force` flag. Without `--force`, `humanizer` exits with an error rather than silently overwriting user files.

### `humanizer academic`
Shorthand for academic mode with optional transformation toggles:

```bash
humanizer academic paper.md --output paper-clean.md
humanizer academic paper.md --add-transitions true --use-passive-voice true --replace-synonyms true --seed 42
```

### `humanizer professional`
Apply workplace/business clarity rules:

```bash
humanizer professional memo.md --output memo-clean.md
```

### `humanizer conversational`
Apply natural conversational phrasing and safe contractions:

```bash
humanizer conversational post.md --output post-clean.md
```

### `humanizer check`
Run the multi-dimensional quality & semantic-preservation evaluator without modifying files:

```bash
humanizer check article.md --context blog --format markdown
humanizer check ./docs --recursive --context technical_docs --format json
```

### `humanizer config init` / `validate`
```bash
humanizer config init
humanizer config init --output custom.toml
humanizer config validate custom.toml
```

### `humanizer version`
```bash
humanizer version
```

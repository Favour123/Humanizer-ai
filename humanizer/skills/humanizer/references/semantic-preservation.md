# Semantic Preservation Checklist

Semantic preservation is the highest-priority invariant of the Humanizer skill and Rust engine. **If an edit risks altering meaning, skip the edit.**

## Entities That Must Remain Intact

1. **Names & Identifiers**: People, organizations, products, places, package names, variable/function names, and proper nouns.
2. **Dates & Times**: ISO dates (`2026-12-03`), historical dates, quarters (`Q3 2025`), deadlines, and timestamps.
3. **Numbers, Statistics & Financial Values**: Counts, percentages (`42.5%`), currencies (`$1,250.00`, `€40M`), sample sizes (`n = 120`), p-values (`p < 0.05`), confidence intervals, and measurement units (`12 ms`, `3.14 kg`).
4. **Technical Terminology**: Standardized domain terms across engineering, medicine, law, finance, and science (e.g., *OAuth 2.0*, *PostgreSQL*, *null hypothesis*, *indemnification*, *force majeure*, *EBITDA*).
5. **Citations & References**: Parenthetical `(Smith et al., 2020)`, numeric `[1, 2]`, Pandoc `[@key]`, LaTeX `\cite{key}`, DOIs, and footnotes.
6. **URLs & Contact Details**: Hyperlinks, email addresses, endpoints, and Markdown link targets.
7. **Code & Markup**: Fenced code blocks, inline code spans, shell commands, configuration keys, and Markdown table structure.
8. **Mathematical Expressions**: Inline (`$...$`) and display (`$$...$$`) LaTeX formulas, equations, and inequalities.
9. **Direct Quotations**: Spoken or written text inside quotation marks (`"..."`, `“...”`) must remain verbatim unless the user explicitly asks to paraphrase a quote.
10. **Claim Strength & Scope**: Preserve qualifiers (*may*, *suggests*, *under condition X*, *in our sample*) so tentative findings are never overstated as universal facts, and definitive results are never watered down.

## Verification Protocol

Before returning rewritten text:
- Confirm every number, date, citation, URL, code snippet, and quotation from the input appears accurately in the output.
- Confirm no new facts, personal experiences, or sources were invented.
- When the Rust CLI is available, run `humanizer check <output-file> --context <context>` to verify automated invariant checks.

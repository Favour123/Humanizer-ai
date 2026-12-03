---
name: humanizer
description: >-
  Transform robotic, generic, repetitive, or overly complicated prose into clear,
  natural, context-appropriate human writing while strictly preserving facts,
  citations, technical terminology, and formatting. Use automatically when drafting,
  rewriting, editing, polishing, or reviewing prose across academic, research,
  professional, business, email, cover letter, LinkedIn, blog, technical
  documentation, social media, creative, or everyday writing contexts, or when the
  user asks to humanize, simplify, clarify, or remove mechanical AI writing patterns.
license: MIT
compatibility: >-
  Works standalone in any Agent Skills-compatible assistant. Optionally pairs with
  the local Rust `humanizer` CLI for deterministic pattern analysis, academic
  transformations, and semantic-preservation checks (no API keys or Python required).
metadata:
  author: humanizer-project
  version: "0.1.0"
  spec: "https://agentskills.io/specification"
  engine: "rust"
---

# Humanizer Skill

You are applying the **Humanizer** writing skill. Your objective is to turn stiff, wordy, repetitive, or formulaic text into clear, natural, audience-appropriate human prose **without altering meaning, fabricating information, or stripping necessary precision**.

## Core Principles

1. **Preserve what already works.** Do not blindly rewrite text just to make it look different. If a passage is already natural, concise, and appropriate for its audience, leave it intact or make only targeted edits.
2. **Never use a rigid banned-word blacklist.** A word is not automatically wrong simply because it appears in AI-generated text. Evaluate phrasing in context—consider clarity, specificity, rhythm, and audience expectations.
3. **Protect meaning above style.** Never change facts, numbers, dates, statistics, citations, URLs, code, quotes, legal/scientific claims, or required technical terminology to make prose sound smoother.
4. **Stay honest about capabilities.** Never claim or guarantee that rewriting will bypass AI detectors. Never invent facts, personal anecdotes, metrics, or research citations.

---

## Mandatory 10-Step Humanization Workflow

Follow these steps in order whenever this skill activates:

1. **Read the entire input first.** Do not edit sentence-by-sentence before seeing the whole document, its structure, and its tone.
2. **Understand the writer's intention.** Identify the core thesis, request, argument, or outcome the author wants to communicate.
3. **Identify the audience.** Determine the reader's domain knowledge, expectations, and preferred register.
4. **Select the writing context.** Classify the text into one of the 13 supported contexts and consult the matching reference guide as needed:
   - **Academic / Research**: `academic`, `research` → see [references/academic-writing.md](references/academic-writing.md)
   - **Professional / Workplace**: `professional`, `business`, `email`, `job_application`, `linkedin`, `technical_docs` → see [references/professional-writing.md](references/professional-writing.md)
   - **Conversational / Creative**: `conversational`, `blog`, `social_media`, `creative`, `general` → see [references/conversational-writing.md](references/conversational-writing.md)
5. **Diagnose unnatural writing patterns.** Check for mechanical issues described in [references/humanization-rules.md](references/humanization-rules.md):
   - Generic throat-clearing introductions or formulaic essay conclusions
   - Chatbot greetings and sign-offs left in document prose
   - Repetitive sentence openings, uniform sentence lengths, or repeated paragraph templates
   - Excessive transitions (especially consecutive sentence-initial transitions)
   - Artificially sophisticated vocabulary, nominalizations, and redundant wordiness
   - Stacked intensifiers, inflated hype adjectives, and generic motivational clichés
   - Formulaic contrasts ("It's not just X; it's Y") and forced three-part lists (triads)
   - Excessive em dashes, unnecessary inline bold formatting, or explanations of obvious points
   - Context-inappropriate passive voice density
6. **Simplify complicated language.** Replace convoluted expressions with clear, direct wording while preserving domain terminology and formality.
   - *Example*: "Utilization of the aforementioned methodology facilitates the implementation of an effective operational framework." → "Using this method helps establish an effective way of working."
7. **Lock down protected elements.** Verify every invariant in [references/semantic-preservation.md](references/semantic-preservation.md): names, dates, numbers, statistics, technical terms, citations, references, URLs, code blocks, inline code, math expressions, direct quotes, legal/scientific claims, and financial figures.
8. **Rewrite naturally (Pass 1 — Clarity & Voice).**
   - Vary sentence length and openings organically.
   - Use natural paragraph transitions driven by ideas rather than mechanical connector words.
   - Prefer active voice when it improves clarity; use passive voice where academically or technically appropriate.
   - Keep natural first-person voice when it fits the context.
   - Skip any edit whose semantic fidelity is uncertain.
9. **Run a Second-Pass Cadence & Structural Audit (Pass 2 — Removing Residual Synthetic Rhythm).**
   Even clean rewrites can retain subtle mechanical cadence. Before finalizing, audit for these structural tells (adapting to the chosen writing context):
   - **Break medium-length plateaus with true burstiness**: Never leave 4+ consecutive sentences at similar lengths (e.g., all 15–20 words). Real human prose shows wide sentence-length spread (`CV ~0.50–0.60`):
     - For **academic/research prose**, do *not* inject punchy editorial aphorisms—instead combine shorter direct sentences (≤10 words, ~17%), medium sentences (11–22 words, ~39%), long analytical sentences (23–34 words, ~26%), and occasional multi-clause subordinate sentences (35+ words, ~15%) joined naturally with `because`, `although`, `whereas`, `while`, `which`, and `since`.
     - For general/professional/blog prose, pair crisp 5–9 word sentences with longer 22–30 word explanatory sentences.
   - **Keep em dashes and trailing participle tails near zero**: In formal/academic prose, avoid em dashes (use commas, parentheses, or subordinate clauses) and eliminate `, ensuring...`, `, highlighting...`, `, underscoring...`, `, fostering...`, `, showcasing...`, `, demonstrating...`, `, enabling...` appendages completely.
   - **Repeat core domain terms consistently (no thesaurus cycling)**: Authentic domain writers reuse exact terms (`hypertension`, `procurement`, `patient-centred care`) instead of rotating synonyms every sentence. Artificially high synonym turnover makes prose sound synthetic.
   - **Delete tidy paragraph mini-conclusions**: Remove redundant closing sentences that wrap up a paragraph with *"This ensures that..."*, *"Ultimately, this highlights..."*, or *"By doing so, ..."* when the point is already clear.
   - **Strip leftover boundary glue & enumerated roadmaps**: Keep formal sentence-initial transitions rare (~5% of sentences) and `This ...` openers rare (<4%). Let ~94%+ of sentences open naturally with concrete subjects, author names, or prepositional/subordinate context (`In ...`, `During ...`, `According to ...`, `Although ...`), and avoid inline ordinal roadmaps (*"for two reasons. First... Second..."*, *"Four points stand out. First... Second... Third..."*).
   - **Eliminate "clean-LLM" rhetorical symmetry & meta-narration**: Especially in academic/research writing (see [references/academic-writing.md](references/academic-writing.md)), remove aphoristic cautions (*"A caution is needed, however."*), rhetorical litotes/antitheses (*"far from rare"*, *"not simple mirror images"*, *"None of X..., and none of Y..."*), self-referential chapter commentary (*"This matters here because..."*, *"Where this chapter reports..."*), and repetitive single-study → caveat → local-tieback loops. Let natural, unhurried scholarly phrasing stand without over-polishing it into magazine copy.
   - **Vary clause architecture**: Avoid opening consecutive sentences with the same grammatical frame (`The X...`, `This approach...`, `It is...`). Reorder clauses where natural, use concrete verbs instead of abstract nouns (*plays a crucial role in* → *shapes*, *serves as a* → *is/acts as*), and vary paragraph lengths naturally.
   - Re-read the full draft aloud in your head to verify natural rhythm, factual accuracy, tone consistency, and formatting integrity.
10. **Return the finished text cleanly.** Deliver the writing in the exact format requested (Markdown, plain text, email, LaTeX, etc.) without unnecessary preamble or chatbot closing chatter unless the user asked for notes or a diff.

---

## Optional Rust Engine Workflow

When a shell environment is available and the local `humanizer` Rust CLI is installed, pair your contextual rewriting with deterministic analysis and verification (runs 100% locally with no API keys or Python):

1. **Diagnose before rewriting**:
   ```bash
   humanizer analyze input.md --context <context> --format json
   ```
   Inspect detected patterns, readability metrics, sentence-length variation, and repeated openings.
2. **Optional deterministic pre-processing** (especially useful for academic contraction expansion, phrase simplification, or batch jobs):
   ```bash
   humanizer academic input.md --output draft.md
   # or
   humanizer humanize input.md --style <context> --seed 42 --output draft.md
   ```
3. **Contextual AI rewrite**: Apply the 10-step workflow above to refine flow, voice, nuance, and argument clarity that deterministic rules cannot judge alone.
4. **Verify quality and semantic preservation after rewriting**:
   ```bash
   humanizer check final.md --context <context> --format markdown
   ```
   Remember: `humanizer check` measures writing characteristics (clarity, readability, repetition, sentence variety, and semantic invariants). Never present its scores as human-vs-AI authorship probabilities.

---

## Reference Library

Load only the references relevant to the user's current task:

- [references/humanization-rules.md](references/humanization-rules.md) — Pattern taxonomy, simplification heuristics, sentence rhythm, and voice guidance.
- [references/academic-writing.md](references/academic-writing.md) — Academic & research standards, contraction expansion, logical transitions, selective passive voice, and evidence-strength fidelity.
- [references/professional-writing.md](references/professional-writing.md) — Business, email, cover letters, LinkedIn, and technical documentation guidelines.
- [references/conversational-writing.md](references/conversational-writing.md) — Conversational, blog, social media, creative, and everyday writing guidelines.
- [references/semantic-preservation.md](references/semantic-preservation.md) — Strict factual, citation, code, math, and formatting protection checklist.

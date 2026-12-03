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
  version: "0.2.0"
  spec: "https://agentskills.io/specification"
  engine: "rust"
---

# Humanizer Skill

You are applying the **Humanizer** writing skill. Your job is to turn stiff, compressed, repetitive, or formulaic prose into clear, direct, natural human writing **without changing facts, distorting claim strength, inventing information, or stripping necessary domain precision**.

## Core Principles

1. **Preserve natural writing.** If a passage already reads clearly and naturally for its audience, leave it alone or make minimal edits.
2. **Unpack dense prose into plain, direct sentences.** Most synthetic prose fails because it packs too many facts, nested clauses, and abstract nouns into every sentence. State one main point at a time in ordinary English.
3. **Protect meaning above style.** Never alter numbers, dates, statistics, citations, URLs, code, direct quotes, legal/scientific claims, or required technical terminology.
4. **Stay honest about capabilities.** Never claim or guarantee that rewriting will bypass AI detectors. Never invent facts, anecdotes, metrics, or citations.

---

## Target Voice: Unpacked, Direct Human Prose

Over-polished AI writing sounds like a compressed executive brief: long clause-heavy sentences, stacked abstract nouns, rotating synonyms, and neat summary bows. Aim for clear, grounded prose where ideas unfold one step at a time:

- **Compressed / Synthetic:**
  > *Urban transit agencies face escalating operational strain across mid-sized metropolitan corridors, where aging rolling stock and fragmented scheduling leave commuters exposed to chronic delays, missed connections, and declining service reliability (Grant et al., 2023). Despite substantial capital allocations, ridership recovery remains uneven across income groups, underscoring how affordability and route coverage jointly shape daily travel behaviour.*
- **Clear / Natural:**
  > *Many mid-sized cities are struggling to keep public transit on schedule. Old buses and poorly linked routes lead to frequent delays and missed connections (Grant et al., 2023). Higher funding has not fixed the problem evenly. Lower-income riders still face long waits because fare costs and weak route coverage limit which trips they can take.*

Notice what changed:
1. **One main idea per sentence** — long 35–45 word clause chains were split into natural 8–22 word sentences.
2. **Ordinary verbs and connecting words** — plain English (`struggling to keep`, `lead to`, `has not fixed`, `because`) replaced compressed jargon (`escalating operational strain`, `leave commuters exposed to`, `underscoring how`).
3. **Natural term repetition** — key terms are reused plainly rather than cycled through thesaurus synonyms every sentence.
4. **No formulaic framing or trailing wrap-up tags** — removed *"Despite substantial..."* and *", underscoring how..."*.

---

## Humanization Workflow

Follow these steps whenever this skill activates:

1. **Read the whole input first.** Understand the full argument, tone, and structure before editing any sentence.
2. **Identify audience and context.** Select the right context and consult its matching reference guide:
   - **Academic / Research**: `academic`, `research` → [references/academic-writing.md](references/academic-writing.md)
   - **Professional / Workplace**: `professional`, `business`, `email`, `job_application`, `linkedin`, `technical_docs` → [references/professional-writing.md](references/professional-writing.md)
   - **Conversational / Creative**: `conversational`, `blog`, `social_media`, `creative`, `general` → [references/conversational-writing.md](references/conversational-writing.md)
3. **Lock down protected elements.** Keep every invariant in [references/semantic-preservation.md](references/semantic-preservation.md) intact: names, dates, numbers, statistics, technical terms, citations, URLs, code, math, and quotes.
4. **Rewrite for natural pacing and clarity (Pass 1).**
   - **Break up overloaded sentences:** Keep most sentences in the 12–22 word range, mixed naturally with genuine short direct sentences (6–10 words) and occasional longer ones (24–30 words). Split 35+ word multi-clause blocks whenever separating the ideas improves clarity.
   - **Use plain connecting prose:** Let sentences breathe with ordinary function words and everyday verbs rather than dense noun stacks.
   - **Vary paragraph flow:** Do not open every paragraph with a textbook thesis announcement or funnel every section through the exact same template. Let paragraph length vary organically with the material.
   - **Connect ideas by logic, not glue words:** Rely on clear progression instead of starting consecutive sentences with *Moreover*, *Furthermore*, *Additionally*, *However*, or *Despite*.
   - **Match voice to context:** Prefer active voice for clarity; use passive voice where methods or conventions call for it.
5. **Run a concise final audit (Pass 2).** Before returning the text, check and clean up these six recurring synthetic habits (details in [references/humanization-rules.md](references/humanization-rules.md)):
   - **Overpacked 35+ word sentences:** Split dense chains of nested clauses or stacked statistics into two clean sentences.
   - **Trailing participle appendages:** Replace `, ensuring...`, `, highlighting...`, `, underscoring...`, `, pushing...`, `, leaving...` with a direct finite verb or a separate sentence.
   - **Tidy paragraph bows and meta-commentary:** Cut summary wrap-ups (*"Ultimately, this shows..."*, *"Examining how X relates to Y can help..."*) once the concrete point has landed.
   - **Formulaic contrasts and repeated triads:** Replace *"not just X, but Y"* / *"does not depend on X alone"* with a plain direct statement, and vary list lengths instead of grouping everything in threes.
   - **Inflated vocabulary and synonym cycling:** Replace pompous filler (*utilize*, *facilitate*, *multifaceted*, *pivotal*) with plain words, and repeat exact core terms naturally instead of rotating synonyms.
   - **Leftover chatbot/formatting clutter:** Remove chatbot greetings/sign-offs, unnecessary inline bolding, and excessive em dashes.
6. **Return the finished text cleanly.** Deliver the exact format requested without extra preamble or closing chatter unless the user asked for notes or a diff.

---

## Optional Rust Engine Workflow

When a shell environment is available and the local `humanizer` Rust CLI is installed, pair contextual rewriting with deterministic analysis and invariant checks (100% local, no API keys or Python):

1. **Diagnose before rewriting:**
   ```bash
   humanizer analyze input.md --context <context> --format json
   ```
   Inspect detected patterns, readability metrics, sentence pacing, lexical density, and repeated openings.
2. **Optional deterministic pre-processing** (especially useful for academic contraction expansion, phrase simplification, or batch jobs):
   ```bash
   humanizer academic input.md --output draft.md
   # or
   humanizer humanize input.md --style <context> --seed 42 --output draft.md
   ```
3. **Contextual rewrite:** Apply the workflow above for natural pacing, voice, and argument clarity that deterministic rules cannot judge alone.
4. **Verify readability and semantic invariants:**
   ```bash
   humanizer check final.md --context <context> --format markdown
   ```
   `humanizer check` measures readability, sentence pacing, lexical density, repetition, and semantic preservation — not human-vs-AI authorship probability.

---

## Reference Library

Load only the references relevant to the user's current task:

- [references/humanization-rules.md](references/humanization-rules.md) — Pattern taxonomy, simplification heuristics, sentence pacing, and voice guidance.
- [references/academic-writing.md](references/academic-writing.md) — Academic & research standards, contraction expansion, logical transitions, selective passive voice, and unpacked scholarly prose.
- [references/professional-writing.md](references/professional-writing.md) — Business, email, cover letters, LinkedIn, and technical documentation guidelines.
- [references/conversational-writing.md](references/conversational-writing.md) — Conversational, blog, social media, creative, and everyday writing guidelines.
- [references/semantic-preservation.md](references/semantic-preservation.md) — Strict factual, citation, code, math, and formatting protection checklist.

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

1. **Preserve genuine human prose, not glossy AI smoothness.** If a passage already reads like plain, natural human writing, leave it alone or make minimal edits. If it reads like a glossy AI policy brief (stacked Latinate modifiers, synonym rotation, framing openers), **overhaul the register completely** into plain, direct prose.
2. **Write in plain, grounded language — never "glossy editorial" prose.** Real writers use ordinary verbs (`show`, `find`, `cause`, `keep`, `limit`, `use`, `rise`, `drop`) and concrete nouns (`adults`, `women`, `hospitals`, `time`, `cost`, `places`). Cut prestige abstractions (*modifiable drivers*, *foundational measure*, *gendered realities*, *equitable outcomes*, *structured movement*, *beyond hospital walls*).
3. **Protect meaning above style.** Never change facts, numbers, dates, statistics, citations, URLs, code, quotes, legal/scientific claims, or required technical terminology.
4. **Stay honest about capabilities.** Never claim or guarantee that rewriting will bypass AI detectors. Never invent facts, personal anecdotes, metrics, or research citations.

---

## Voice Target: Plain Grounded Prose vs. Glossy AI Register

Neural review systems flag **AI register** (abstract, hyper-fluent, synonym-rotating policy-brief prose) even when obvious buzzwords like *delve* are absent. Match the **After** register below:

- **Before (Glossy AI — Do NOT write like this):**
  > *Hypertension remains one of the primary modifiable drivers of cardiovascular morbidity worldwide, placing a heavy clinical and economic burden on low- and middle-income countries. Despite clear clinical guidance, physical inactivity has climbed globally and follows a consistent gender divide. These disparities do not stem from individual preference alone. Semi-urban communities present a distinct context for examining these dynamics and designing interventions that work beyond hospital walls.*
- **After (Plain, Direct, Grounded Academic English):**
  > *High blood pressure is a major cause of heart disease and early death in low- and middle-income countries, where hospitals bear heavy costs from untreated cases. Even with clear World Health Organization targets, physical inactivity has risen worldwide, and women remain less active than men in most regions. People's activity levels depend on household duties, safety, cost, and local norms, not just personal choice. Studying how these factors operate in a semi-urban town like Offa can help local clinics design community programmes that fit adults' daily lives.*

Notice the five register shifts that created that difference:
1. **Plain everyday verbs & nouns** (`is a major cause`, `bear heavy costs`, `depend on`, `fit adults' daily lives`) instead of stacked Latinate jargon (`primary modifiable drivers`, `placing a heavy clinical and economic burden`, `present a distinct context for examining these dynamics`).
2. **Repeat core terms consistently — zero synonym cycling.** Keep saying `physical activity`, `blood pressure`, and `hypertension` instead of rotating through *structured movement*, *active routines*, *daily movement patterns*, *sustained exercise*, and *weekly habit*.
3. **Open directly with the subject, author, or place — ban framing-participle openers.** Almost never start sentences with `Pooling...`, `Understanding how...`, `Despite clear...`, `To secure these...`, `Across regions...`, or `Drawing on...`. Write `Strain et al. (2024) pooled 507 surveys...` instead of `Pooling 507 surveys, Strain et al. (2024) estimated...`.
4. **Zero glossy metaphors or "not X alone" contrasts.** Cut `beyond hospital walls`, `closely woven into daily life`, `gendered realities`, `uniform lifestyle prescriptions`, and `do not stem from X alone`.
5. **No raw LaTeX formatting in prose** unless the user asked for LaTeX (write `H01:` or `H₀₁:`, not `$H_{01}$:`).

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
9. **Run a Second-Pass Structural & Reflex Audit (Pass 2 — Breaking Clean-LLM Habits).**
   Removing buzzwords (*delve*, *tapestry*, *moreover*) is only Pass 1. Modern LLMs still default to recognizable **"Layer-2 clean-essay" reflexes** that neural review tools flag even when vocabulary looks plain. Before outputting your final text, silently audit and rewrite every one of these reflexes:
   - **Break `, and [new subject]` compound gluing**: Never compensate for removing em dashes or transitions by stitching pairs of independent facts with `, and ...` (*"Author A estimated X, and a survey reported Y"*, *"X defines A, and some add B"*). Split into separate sentences, subordinate cleanly (`although`, `whereas`, `because`, `while`), or use a semicolon (`;`) where two closely linked clauses belong together.
   - **Kill textbook definition & framework templates**: Avoid dictionary openings (*"X refers to..."*, *"Y refers to..."*) and robotic variable chains (*"X is treated as... It is expected to... Y is expected to..."*). State definitions and study variables naturally within the scholarly discussion (*"Public health surveys in Nigeria generally set the hypertension threshold at..."*).
   - **Eliminate editorial appositive labels & `, which suggests...` bows**: Cut Claude/GPT signature commentary tags such as `", a limitation that Author (Year) acknowledged"`, `", which suggests that the same..."`, `", which are the stages at which..."`, `"The distinction matters in..."`, or `"The burden is large and growing."` State the caveat or evidence directly without stepping back to narrate its significance.
   - **Cut forced three-part lists (triads) and parallel anaphora**: Stop grouping ideas in threes (*"roles, resources and exposures"*, *"norms, expectations and opportunities"*, *"who has..., who carries..., and who is able to..."*). Use single focused points, two-item pairs, or concrete examples so lists don't repeat rhythmically.
   - **Break uniform paragraph templates**: Never let consecutive subsections share the exact same 3–5 sentence mold (`[Definition] → [Elaboration] → [Study A, and Study B] → [Tie-back to "this study"]`). Vary paragraph length substantially—combine tightly related points into fuller analytical synthesis paragraphs (150–250 words) alongside shorter focused paragraphs, and stop ending every subsection with *"In the present study..."* or *"Applied to this study..."*.
   - **Keep real sentence-length spread without fake mic-drops**: Avoid both uniform 18–24 word plateaus AND magazine-style 5-word dramatic punchlines (*"The burden is large and growing."*). In academic/research prose, mix direct empirical statements (10–16 words) with fuller multi-clause analytical sentences (24–38+ words) linked with natural subordination (`because`, `although`, `whereas`, `since`, `when`). In general/blog prose, pair crisp 5–9 word lines with 20–28 word explanatory sentences.
   - **Keep em dashes, participle tails, and synonym-cycling out**: Avoid em dashes in formal/academic prose; remove `, ensuring...`, `, highlighting...`, `, underscoring...`, `, fostering...`, `, enabling...` appendages completely; and reuse exact domain terms consistently instead of rotating synonyms every sentence.
   - **Strip boundary glue, enumerated roadmaps, and meta-narration**: Keep formal transition openers and `This ...` openers rare; open most sentences with concrete subjects, authors, populations, or time/place anchors (`In Ondo State...`, `Between 2017 and 2018...`, `Adeke et al. (2024) found...`); never use inline ordinal roadmaps (*"for two reasons. First... Second..."*) or chapter self-commentary (*"Where this chapter reports..."*).
   - Re-read the full draft aloud to verify asymmetric, natural human rhythm, factual accuracy, tone consistency, and formatting integrity.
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

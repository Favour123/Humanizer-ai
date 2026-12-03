# Academic & Research Writing Guidelines

Use this reference for **Academic** (`academic`) and **Research** (`research`) writing contexts: journal articles, theses, literature reviews, conference papers, methodology sections, and grant proposals.

## Core Expectations

- Maintain scholarly rigor, objective tone, and precise disciplinary terminology.
- Simplify convoluted syntax and filler **without** dumbing down concepts or flattening technical distinctions.
- Preserve the exact strength of claims (do not turn *"suggests"* into *"proves"*, or *"correlated with"* into *"caused by"*).

## 1. Contractions

- Expand informal contractions in formal academic prose (`can't` → `cannot`, `don't` → `do not`, `they're` → `they are`, `it's` → `it is` or `it has`).
- **Always disambiguate** `'s` (`it's been` → `it has been` vs. `it's clear` → `it is clear`) and `'d` (`they'd shown` → `they had shown` vs. `they'd expect` → `they would expect`).
- **Never expand possessives** (`Smith's model`, `the authors' dataset`, `the participants' responses`).
- Preserve contractions inside direct quotations.

## 2. Academic Transitions

Available transitions grouped by logical function:
- **Addition**: *Moreover*, *Furthermore*, *Additionally*, *In addition*
- **Cause / Effect**: *Therefore*, *Consequently*, *Hence*, *As a result*
- **Contrast**: *However*, *Nevertheless*, *Nonetheless*, *In contrast*
- **Comparison**: *Similarly*
- **Illustration**: *For instance*, *In particular*

**Strict rules:**
- Only insert a transition when the logical relationship between adjacent sentences genuinely supports it.
- Never insert transitions randomly just to sound scholarly.
- Never place transitions at the beginning of consecutive sentences.
- Do not repeat the same transition within a paragraph.

## 3. Passive vs. Active Voice

- Passive voice is appropriate in methods descriptions or when the procedure/object matters more than the experimenter (*"Samples were incubated at 37 °C"*).
- Active voice is often clearer for stating contributions, arguments, and results (*"We evaluate three regularization schedules"* or *"The model reduces error by 4.2%"*).
- Never force passive voice onto intransitive verbs, complex multi-clause sentences, or statements where naming the actor prevents ambiguity.

## 4. Vocabulary & Synonyms

- Prefer accurate scholarly terms over inflated pseudo-academic jargon (*"use"* or *"employ"* over *"leverage"* or *"utilize"*).
- Never replace standardized terms (*null hypothesis*, *confidence interval*, *p-value*, *ground truth*, *ablation study*).
- Never swap words inside fixed academic expressions (*in contrast*, *as a result*, *take into account*).

## 5. Citations & Evidence Integrity

- Preserve every citation format exactly: APA `(Smith et al., 2024)`, IEEE `[1, 2]`, Pandoc `[@key]`, LaTeX `\cite{key}`, footnotes, and page numbers.
- Never invent, edit, or reorder bibliographic citations.
- Keep statistical expressions (`p < 0.05`, `n = 148`, `95% CI [0.41, 0.68]`) verbatim.

## 6. Avoiding "Clean-LLM" Academic Discourse Patterns

Removing obvious buzzwords (*delve*, *tapestry*, *moreover*) is not enough for scholarly writing. Modern LLMs default to a recognizable **"clean essay" cadence** that reads polished on the surface yet feels synthetic in academic review. Actively eliminate these five discourse habits:

1. **Enumerated "Tour-Guide" Roadmaps in Prose**
   - *Avoid:* *"It has four parts. The first clarifies... The second sets out... The third reviews..."* / *"The model suits this study for two reasons. First, ... Second, ..."* / *"Four points stand out. First, ... Second, ... Third, ... Fourth, ..."*
   - *Prefer:* State the scope or synthesis directly in connected thematic prose without ordinal numbering (`First... Second... Third...`) inside running paragraphs.

2. **Aphoristic Editorial Punchlines (Magazine Cadence)**
   - *Avoid:* Short 4–8 word rhetorical mic-drops such as *"A caution is needed, however."*, *"The two are not simple mirror images."*, *"Blood pressure control is a narrower idea."*, or *"Studies that report only overall associations would miss this."*
   - *Prefer:* Fold conceptual distinctions and methodological caveats directly into substantive sentences anchored in author findings and definitions. Academic sentence-length variety should come from mixing straightforward empirical sentences (12–18 words) with fuller comparative synthesis sentences (22–34 words)—**not** from injecting punchy blog-style one-liners.

3. **Symmetrical Antitheses, Litotes & Rhetorical Echoes**
   - *Avoid:* Balanced poetic pairings (*"far from rare"*, *"not necessarily the same"*, *"different routes to the same outcome"*, *"None of this evidence comes from X, and none of it asks Y"*, or neat `X fills A, while Y fills B, so Z in quite different ways and under very different constraints`).
   - *Prefer:* Plain, asymmetric, direct academic reporting focused on the empirical facts.

4. **Self-Referential Meta-Narration**
   - *Avoid:* Narrating what the chapter or study is doing (*"This matters here because..."*, *"Where this chapter reports such findings, it keeps to..."*, *"This study adopts that broader meaning."*, *"That leaves open the question this study raises:"*, *"Table 2.1 shows how the levels are applied in this study."*).
   - *Prefer:* State the operational definition, methodological constraint, or research gap directly, and refer to tables parenthetically (e.g., `(Table 2.1)`).

5. **Mechanical "Single Study → Caveat → Local Tie-Back" Loops**
   - *Avoid:* Reviewing one paper per paragraph and ending every single subsection with an identical caveat linking back to your study site.
   - *Prefer:* Synthesize **multiple authors within the same paragraph** around shared findings, divergent denominators, sample designs, or measurement limits—just as dense empirical reporting does—and reserve consolidated gap analysis for the dedicated gap section.

## 7. Empirically Calibrated Academic Writing Benchmarks

Derived from anonymized stylometric analysis across 29 multi-discipline academic submissions (theses, critical appraisals, nursing reflections, essays, and portfolios):

| Writing Characteristic | Authentic Academic Target | Synthetic / Over-Polished Risk |
| :--- | :--- | :--- |
| **Sentence-length spread (CV)** | `0.50 – 0.60` (mean ~21–24 words) | Tight clustering (`CV < 0.30`) or uniform 16–20 word streaks |
| **Long subordinate sentences (≥23w)** | `~38% – 44%` (using `because`, `although`, `whereas`, `which`, `since`) | Choppy flat SVO chains with few subordinate clauses |
| **Lexical diversity (MATTR-100)** | `0.67 – 0.72` (consistent reuse of core domain terms) | `> 0.75` from artificially rotating synonyms for the same concept |
| **Trailing participle tails** (`, ensuring...`) | `0` per 1,000 words | Repeated `, ensuring / , highlighting / , underscoring...` endings |
| **Em dashes (`—`)** | `< 0.3` per 1,000 words (near zero) | Frequent em dashes (`> 1.5` per 1,000 words) |
| **Formal transition openers** | `~4% – 6%` of sentences | `> 15%` or consecutive transition openers |
| **`This ...` sentence openers** | `< 4%` of sentences | Chains of *"This shows..."*, *"This ensures..."*, *"This matters..."* |
| **Passive voice** | Organic `~6 – 8` per 1,000 words (methods & definitions) | Blanket active-only rewriting OR >55% mechanical passive |

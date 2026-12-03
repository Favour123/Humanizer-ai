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

5. **Mechanical "Single Study → Caveat → Local Tie-Back" Loops & Cookie-Cutter Mini-Paragraphs**
   - *Avoid:* Writing every subsection as a neat 3–5 sentence mini-paragraph following `[Textbook definition] → [3-item list] → [Study A, and Study B] → ["In the present study..." / "Applied to this study..." wrap-up]`.
   - *Prefer:* Synthesize **multiple authors within fuller, uneven paragraphs** around shared findings, divergent denominators, sample designs, or measurement limits—and reserve consolidated study framing for the dedicated conceptual/gap section rather than repeating *"In the present study..."* at the end of every subsection.

6. **Layer-2 Syntactic Reflexes (What LLMs Fall Back To After Buzzwords Are Removed)**
   When obvious clichés and em dashes are removed, LLMs still trigger neural detectors through five subtler reflexes—replace every one of them:
   - **`, and [new independent clause]` stitching**:
     - *Avoid:* *"Survey A estimated prevalence at 32.5%, and a 2017 national survey reported 38%."* / *"Model A grouped 23 studies, and Author B found barriers across five domains."*
     - *Prefer:* Separate independent empirical findings cleanly or connect them through logical subordination/semicolons (*"National estimates have climbed from 8.5% in 1995 to 32.5% by 2020 (Adeloye et al., 2021); a 2017 nationwide screening put adult prevalence even higher at 38% (Odili et al., 2020)."*).
   - **Dictionary openings & robotic variable templates**:
     - *Avoid:* *"Physical activity refers to..."* / *"Blood pressure control refers to..."* / *"Gender is treated as the main independent variable. It is expected to shape... Physical activity is expected to influence..."*
     - *Prefer:* Anchor definitions directly in disciplinary usage (*"Under WHO guidelines, adults are advised to..."*, *"Clinical thresholds in Nigerian hypertension surveys sit at 140/90 mmHg..."*) and describe analytical relationships in varied, concrete clauses.
   - **Appositive editorial labels & `, which suggests/are...` commentary tails**:
     - *Avoid:* *"Self-report introduces recall error, a limitation that Author (2024) acknowledged."* / *"...which suggests that the same social arrangement can carry different consequences."* / *"...which are the stages at which gaps appear."*
     - *Prefer:* State the methodological constraint or empirical point directly (*"Adeke et al. (2024) noted that self-reported IPAQ minutes are vulnerable to recall bias."*) without adding an abstract takeaway tail.
   - **Dense 3-part nominal triads & parallel anaphora**:
     - *Avoid:* Repeating 3-item lists in paragraph after paragraph (*"roles, resources and exposures"*; *"norms, expectations and opportunities"*; *"who has leisure time, who carries caregiving work, and who can seek care"*).
     - *Prefer:* Keep triads sparse (`< 8` per 1,000 words) and vary between single focused nouns, two-item pairs, and concrete empirical examples.
   - **Magazine-style short punchlines disguised as burstiness**:
     - *Avoid:* Dropping 4–7 word dramatic sentences (*"The burden is large and growing."*, *"The distinction matters in Nigeria..."*) into scholarly prose.
     - *Prefer:* Fold the trend directly into the data sentence (*"Hypertension prevalence in Nigeria rose nearly fourfold between 1995 and 2020..."*).

## 7. Empirically Calibrated Academic Writing Benchmarks

Derived from anonymized stylometric analysis across 29 multi-discipline academic submissions (theses, critical appraisals, nursing reflections, essays, and portfolios):

| Writing Characteristic | Authentic Academic Target | Synthetic / Over-Polished Risk |
| :--- | :--- | :--- |
| **Sentence-length spread (CV)** | `0.50 – 0.65` (mean ~21–26 words) | Tight clustering (`CV < 0.42`) or uniform 16–24 word streaks |
| **Word length & jargon density** | Mean `~5.4` letters; `~25–28%` words ≥8 letters | Glossy Latinate register (`> 6.0` letters/word, `> 35%` ≥8-letter words) |
| **Framing-participle / concessive openers** | `< 3%` (`1.5%` empirical baseline) | `> 12%` (`Pooling...`, `Understanding...`, `Despite...`, `To secure...`, `Across...`) |
| **Paragraph-length variation** | Uneven organic paragraphs (`CV > 0.35`) | Cookie-cutter 3–5 sentence mini-paragraphs (`CV < 0.28`) |
| **Compound `, and [clause]` stitching** | `~1.0` per 1,000 words | `> 4.0` per 1,000 words (stitching separate facts with `, and`) |
| **3-part nominal lists (triads)** | `< 8` per 1,000 words | `> 12` per 1,000 words or parallel `who..., who..., and who...` |
| **Dictionary / appositive / meta-tails** | `0` per 1,000 words | Repeated `refers to`, `, a limitation that...`, `, which suggests...` |
| **Lexical diversity (MATTR-100)** | `0.67 – 0.72` (consistent reuse of core domain terms) | `> 0.76` (especially `> 0.80`) from rotating synonyms for one concept |
| **Trailing participle tails** (`, ensuring...`) | `0` per 1,000 words | Repeated `, ensuring / , highlighting / , underscoring...` endings |
| **Em dashes (`—`) / Semicolons (`;`)** | Em dashes `< 0.3 / 1k`; semicolons `~2–3 / 1k` | Frequent em dashes (`> 1.5 / 1k`) with zero semicolons |
| **Formal transition & `This ...` openers** | Transitions `~4% – 6%`; `This ...` `< 4%` | `> 15%` transitions or chains of *"This shows..."*, *"This matters..."* |
| **Passive voice** | Organic `~6 – 8` per 1,000 words (methods & definitions) | Blanket active-only rewriting OR >55% mechanical passive |

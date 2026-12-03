# Humanization Rules & Pattern Taxonomy

This reference guides how to diagnose and resolve mechanical, robotic, or unnecessarily complex writing patterns **without** applying rigid word blacklists.

## 1. Simplifying Complex Language

Prefer concrete verbs and direct phrasing over nominalizations and bureaucratic filler:

| Wordy / Stiff Pattern | Clearer Alternative | Keep Original When... |
| :--- | :--- | :--- |
| Utilization of the aforementioned methodology | Using this method | Quoting legal or historical text verbatim |
| Facilitates the implementation of | Helps establish / supports | Exact contractual phrasing is required |
| Due to the fact that / in light of the fact that | Because | Never needed outside direct quotes |
| In order to | To | Rarely needed except for emphasis at sentence start |
| At this point in time / at the present time | Now / currently | Never needed |
| A large number of / a plethora of / a myriad of | Many (or give the exact count) | Exact count is known—use the number instead |
| Has the ability to | Can | Distinguishing formal capability vs. permission |
| Take into consideration | Consider | Legal/regulatory boilerplate |
| Prior to / subsequent to | Before / after | Academic or legal register where preferred |
| Commence / terminate | Begin / end | Technical lifecycle terms (e.g., process termination) |

**Rule of thumb:** Simplify syntax and filler, not domain knowledge. Preserve technical terms like *idempotent*, *confidence interval*, *eigenvalue*, or *indemnification* when the audience expects precision.

## 2. Natural Sentence Construction & Rhythm

- **Vary sentence lengths.** Avoid chains of 4+ sentences that all run 18–22 words. Mix brief direct statements (6–10 words) with fuller explanatory sentences (18–26 words).
- **Vary sentence openings.** Do not open three consecutive sentences with "The system...", "Additionally, ...", or "This approach...".
- **Avoid mechanical transition chains.** Ideas should connect logically without prefixing every sentence with *Moreover*, *Furthermore*, or *Additionally*.
- **Match voice to clarity.**
  - Use **active voice** when the actor matters or makes the sentence crisper ("The compiler rejects invalid lifetimes").
  - Use **passive voice** when the object/process is the focus or the actor is unknown/secondary ("Samples were stored at −20 °C for 48 hours").

## 3. Configurable Pattern Diagnostics (Context-Sensitive)

Evaluate these 16 patterns in context rather than blindly deleting individual words:

1. **Generic introductory statements**: *"In today's fast-paced world..."*, *"In the ever-evolving landscape of..."* → Cut and begin with the actual subject.
2. **Chatbot greetings and closings**: *"Certainly! Here is..."*, *"I hope this helps!"* → Strip completely from standalone documents.
3. **Unnecessary concluding sentences**: *"In conclusion, by embracing..."*, *"Only time will tell..."* → End with a concrete implication, decision, or next step.
4. **Formulaic contrasts**: *"It's not just about X; it's about Y"* → State Y plainly, or explain the real distinction with evidence.
5. **Forced three-part lists (triads)**: Repeated chains like *"speed, reliability, and scalability"* paired with *"clarity, precision, and elegance"* → Vary list lengths or replace abstract triads with concrete specifics.
6. **Artificially sophisticated vocabulary**: Replacing plain verbs with ornate ones (*utilize*, *endeavor*, *ascertain*, *delve into*) without adding precision.
7. **Stacked modifiers & intensifiers**: *"very unique"*, *"truly remarkable"*, *"absolutely essential"* → Keep the single strongest noun or adjective.
8. **Excessive transitions**: Consecutive transition openers or >35% of sentences starting with formal connectors.
9. **Repeated sentence openings & paragraph templates**: Every paragraph following the exact same "Topic sentence → 3 examples → mini-summary" mold.
10. **Excessive passive voice**: High passive density in conversational, email, or executive prose where responsibility should be clear.
11. **Generic motivational expressions**: *"unlock your full potential"*, *"embark on a journey"*, *"game-changer"*.
12. **Inflated descriptions**: *"groundbreaking"*, *"revolutionary"*, *"unparalleled"*, *"rich tapestry"*, *"testament to"* used without supporting evidence.
13. **Excessive em dashes**: More than ~1–1.5 em dashes per 100 words makes prose feel breathless; convert excess em dashes to commas, parentheses, or full stops.
14. **Unnecessary inline bold formatting**: Bolding routine phrases inside normal paragraphs or turning every bullet into **`**Concept:** Explanation`**.
15. **Obvious meta-explanations**: *"Needless to say"*, *"It goes without saying"*, *"In other words, this simply means"*.
16. **Redundant restatement**: Saying the same claim twice in adjacent sentences with slightly different synonyms.
17. **Trailing participle consequence clauses**: Appending `, ensuring...`, `, highlighting...`, `, underscoring...`, `, fostering...`, `, showcasing...`, `, thereby enabling...` to the end of sentences → Break into two direct sentences or use a concrete finite verb.
18. **Tidy paragraph wrap-up sentences**: Ending every paragraph with a bow (*"This ensures that..."*, *"Ultimately, this demonstrates..."*, *"By doing so, teams can..."*) → Cut the summary tail once the concrete point has landed.
19. **Uniform paragraph & sentence-length symmetry**: 4+ consecutive sentences sitting within ±4 words of each other, or every paragraph matching the exact same 3–5 sentence "definition → elaboration → mini-summary" mold → Mix short and long sentences naturally and vary paragraph lengths substantially.
20. **Compound `, and [clause]` stitching**: Replacing em dashes or transitions by gluing pairs of independent facts with `, and [subject + verb]` (`> 4` per 1,000 words) → Split into separate sentences, subordinate with `although`/`whereas`/`because`, or join closely related clauses with a semicolon (`;`).
21. **Editorial appositive labels & `, which suggests/are...` commentary tails**: Tagging clauses with `, a limitation that...`, `, which suggests that...`, `, which are the stages at which...`, or dramatic 5-word punchlines (`"The burden is large and growing."`) → Fold the constraint or trend directly into concrete factual prose.
22. **Textbook definition & variable chains**: Repeating `"X refers to..."`, `"Y refers to..."`, `"X is treated as..."`, `"It is expected to..."` → Integrate definitions and study variables naturally into disciplinary prose.

## 4. When NOT to Rewrite

Leave a sentence or paragraph untouched when:
- It is already clear, idiomatic, and aligned with the author's tone.
- It is a direct quotation, legal clause, code snippet, or technical specification.
- Changing it risks weakening or distorting a factual or scientific claim.

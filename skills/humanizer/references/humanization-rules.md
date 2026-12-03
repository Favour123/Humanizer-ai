# Humanization Rules & Pattern Taxonomy

This reference guides how to diagnose and resolve mechanical, compressed, or overly complex writing patterns **without** applying rigid word blacklists.

## 1. Simplifying Complex Language

Prefer concrete verbs and plain phrasing over nominalizations and bureaucratic filler:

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

## 2. Natural Sentence Pacing & Density

- **State one main point per sentence.** Split 35+ word clause-heavy sentences whenever breaking them apart makes the claim easier to follow.
- **Vary sentence lengths organically.** Mix brief direct statements (6–10 words) with clear medium sentences (12–22 words) and occasional longer explanatory ones (24–30 words). Avoid running 4+ consecutive sentences at the exact same length.
- **Let prose breathe with ordinary connecting words.** Over-compressed text strips out everyday verbs and function words (`that`, `when`, `for`, `there are`, `it is`, `many people`) in favor of dense noun stacks. Unpack stacked modifiers into plain clauses.
- **Vary sentence and paragraph openings.** Do not open consecutive sentences with the same grammatical frame (`The system...`, `Additionally, ...`, `Despite ...`, `This approach...`).
- **Match voice to clarity.**
  - Use **active voice** when naming the actor makes the point sharper (*"The compiler rejects invalid lifetimes"*).
  - Use **passive voice** when the process or object is the focus (*"Samples were stored at −20 °C for 48 hours"*).

## 3. Configurable Pattern Diagnostics (Context-Sensitive)

Evaluate these 16 patterns in context rather than blindly deleting individual words:

1. **Generic introductory statements**: *"In today's fast-paced world..."*, *"In the ever-evolving landscape of..."* → Cut and begin with the actual subject.
2. **Chatbot greetings and closings**: *"Certainly! Here is..."*, *"I hope this helps!"* → Strip completely from standalone documents.
3. **Tidy wrap-up conclusions**: *"In conclusion, by embracing..."*, *"Ultimately, this demonstrates..."*, *"Examining how X relates to Y can help..."* → End cleanly once the concrete point has landed.
4. **Formulaic contrasts**: *"It's not just about X; it's about Y"* or *"does not depend on X alone"* → State the real point directly.
5. **Forced three-part lists (triads)**: Repeating three-item groups in paragraph after paragraph → Vary list lengths or give one concrete example.
6. **Artificially sophisticated vocabulary & synonym cycling**: Replacing plain verbs with ornate ones (*utilize*, *endeavor*, *delve into*) or rotating synonyms every sentence → Use plain words and repeat core terms naturally.
7. **Stacked modifiers & intensifiers**: *"very unique"*, *"truly remarkable"*, *"absolutely essential"* → Keep the single strongest noun or adjective.
8. **Excessive transitions**: Consecutive sentence-initial transitions (*Moreover*, *Furthermore*, *Additionally*, *However*) → Let logical order carry the connection.
9. **Repeated openings & uniform paragraph templates**: Consecutive paragraphs following the exact same thesis → 3 examples → summary mold → Vary structure and paragraph length organically.
10. **Context-inappropriate passive voice**: Heavy passive phrasing in email, business, or conversational prose where responsibility should be clear.
11. **Generic motivational clichés**: *"unlock your full potential"*, *"embark on a journey"*, *"game-changer"*.
12. **Inflated hype adjectives**: *"groundbreaking"*, *"revolutionary"*, *"unparalleled"*, *"rich tapestry"*, *"testament to"* used without evidence.
13. **Excessive em dashes**: Convert excess em dashes into commas, parentheses, or full stops—especially in formal and academic prose.
14. **Unnecessary inline bold formatting**: Bolding routine phrases inside normal paragraphs or turning every bullet into **`**Concept:** Explanation`**.
15. **Obvious meta-explanations**: *"Needless to say"*, *"It goes without saying"*, *"Where this chapter reports..."*.
16. **Trailing participle consequence clauses**: Appending `, ensuring...`, `, highlighting...`, `, underscoring...`, `, pushing...`, `, leaving...` to the end of sentences → Use a direct finite verb or a separate sentence.

## 4. When NOT to Rewrite

Leave a sentence or paragraph untouched when:
- It is already clear, idiomatic, and aligned with the author's tone.
- It is a direct quotation, legal clause, code snippet, or technical specification.
- Changing it risks weakening or distorting a factual or scientific claim.

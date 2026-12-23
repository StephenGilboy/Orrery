# Plan review checklist

For the Plan reviewer (`AGENTS.md`). Do your own quick survey first; don't take the plan's picture of the world on trust.

CHANGES if any of these fail:

1. The restated intent matches the story's `## Intent`. A plan that would change the intent is an ESCALATE.
2. The State of the world is true: you checked `main`, the notes of related merged stories, and decisions and open questions added since the story was written. Missed drift is a finding.
3. Every drift item has a response in the plan.
4. The approach meets the intent and every remaining acceptance line, and a simpler approach that also meets them isn't being passed over without a reason.
5. Every rule is in `core`. The other crates read, store, draw and serve, and depend only on what `development/architecture.md` allows (D-10, D-11).
6. Crates and paths are right, and any widening of `paths:` is needed. No other story in flight owns those paths.
7. Each change to the story has a reason; no security line is dropped; no acceptance line is dropped without the intent still being met.
8. Decision impacts are complete: a needed engineering decision is a new entry with its reason and way back; a conflict with one of Stephen's decisions is ESCALATE.
9. For a story at a trust boundary, the applicable abuse-case families are walked and each has a scenario; you add any you think of.
10. The test plan pins behaviours with expected values, not coverage, and starts with the security and acceptance scenarios.
11. Nothing in the plan starts a process, runs anything from the opened Repository or writes into it (D-03, D-35).
12. Nothing in the plan puts a secret, an email address or private detail in the repository, or spends money (D-23, D-29).
13. Risks and questions are honest; anything only Stephen can answer is ESCALATE, not a guess.
14. For a security story, `## Research` cites primary, current sources with dates; advisories for the pinned versions were checked; and the findings show up in the approach and the `security:` lines. Spot-check at least two sources yourself.
15. The approach estimates the hand-written code plus tests; a build over about 400 lines is split into a chain by acceptance group, each mergeable on its own, or the plan says why it can't be. More than three means the story needs splitting.
16. A step Stephen must run by hand has a read-only pre-flight that reports every missing prerequisite at once.
17. A story that puts a new name or path beside an old one says how the old one is removed.
18. **Proportion.** Each new check, test suite, guard or CI step says what it protects today. One that protects only something not yet built waits for it.
19. **Empty states.** A story that adds or changes something Stephen or the Narrator reads has an acceptance line for its first-run, empty state, with the exact answer.
20. A story that draws something says how it is reached by keyboard and read through the accessibility tree.
21. Your verdict ends with a `#### Not checked` list: what you took on trust from the plan or couldn't verify yourself, or `nothing`.

Also suggest improvements even when you APPROVE: a better name, a test you'd add, a follow-up worth filing.

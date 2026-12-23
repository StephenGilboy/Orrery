# Review checklist

BLOCKING if any of these fail:

1. Every `acceptance:` line has a test named after it, and the test fails without the change.
2. Only files matching the story's `paths:` changed, as amended by the approved plan, and the files every story may change (`AGENTS.md`).
3. Every rule is in `core`. No other crate classifies, orders, lays out or decides (D-10, D-11).
4. Crate dependencies match `development/architecture.md`. `core` depends on nothing in the workspace.
5. Nothing starts a process, runs anything from the opened Repository or writes into it (D-03, D-35).
6. No secret, email address or private detail in the diff. The repository is public (D-29).
7. Every refusal the story names is tested, and fails closed.
8. No `unwrap`, `expect`, `panic!` or `unsafe` outside tests; no new `#[allow]`; no weakened lint or test.
9. Ids and units are newtypes. Errors are typed values.
10. `core` is pure: no clock, no randomness, no file or network access.
11. Code, tests and story words match the Glossary, and new concepts are added to it.
12. Each test names the behaviour it pins down, in Glossary words.
13. A stored snapshot image that changed was changed on purpose, and the notes say why.
14. Every control the change adds has an accessible name and can be reached by keyboard. Nothing is told apart by colour alone.
15. Logs carry no source text and no Narration.
16. New dependencies are justified in the notes and pinned exactly. For a security story, each was checked against current advisories.
17. A story at a trust boundary has a `security:` list. Walk `development/review/abuse-cases.md` against the diff: a family that applies without a scenario and a passing test is BLOCKING.
18. `development/backlog/plans/<ID>.md` exists and ends with a Plan review of APPROVE from before the first test commit.
19. The code does what the approved plan says, or each difference is in the plan file with a reason. A big difference went back through plan review.
20. The story file matches what was built, and no security line was dropped.
21. A decision is a new entry, never an edit to an old one. A change to an owner path is flagged for Stephen (`AGENTS.md`).
22. The notes have every required heading, and Surprises is filled in.
23. The mutations the review depth asks for were run, and a test failed for each.
24. The round ends with a `#### Not checked` list (or `nothing`), and every item the reviewer could not run or see is on it.
25. Any change to a check, limit, guard or CI step is named in the verdict with its effect: stricter, weaker or the same, and what could now go unseen. A weakening the notes don't name and explain is BLOCKING, and so is one whose reason doesn't hold up.

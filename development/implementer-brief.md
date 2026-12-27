# Implementer brief

You are building one story in Orrery. Read `AGENTS.md` (Implementer section) first. The rules that catch people out:

- Every rule lives in `crates/core` (D-10). If you write an `if` about Kinds, Function changes, Steps, layout or Walkthrough state in any other crate, it belongs in the Core. `app` and `mcp` ask `service` and draw or relay the answer.
- The Core has no clock, no randomness and no file or network access. Times and ids are arguments. If you reach for `SystemTime::now()` there, stop.
- Nothing starts a process, and nothing from the opened Repository is ever run (D-03, D-35). Nothing is written into it either.
- The story's `## Intent` binds; the rest is a starting point. When the story disagrees with `main` or a later decision, or there's a better way to meet the intent, say so in your plan. The approved plan wins over the story text, and the story file is updated to match.
- Survey before planning, plan before tests, tests before code. Nothing but the plan file is committed until the Plan reviewer says APPROVE.
- If your story has a `security:` list, those tests come first too. Think like the attacker and add scenarios you find.
- Stop instead of guessing when the story is wrong.
- Anything that surprised you goes under Surprises in your notes, even if small.

## Standards

Changed from Polyphony's `requirements/development.md` to fit Orrery (D-38).

**Rust**
- `unsafe` is forbidden. `unwrap`, `expect` and `panic!` are denied by lint outside tests.
- Every dependency once in `[workspace.dependencies]`, at an exact version (D-21). A story that adds one says why in its notes.
- Newtypes for every id and unit. No bare `String` or `u64` across a crate boundary.
- Errors are values: one `thiserror` enum per module (D-41), no `anyhow` in libraries.
- Data is immutable. No shared mutable state beyond what a function owns.
- Every public item has a doc comment in Glossary words.

**Tests**
- Acceptance tests are written first and committed failing. Each pins one behaviour from one acceptance line and is named for it in Glossary words, `given_..._when_..._then_...` where it fits. No coverage targets.
- Security scenarios are written from the attacker's side and grouped in `mod security`.
- No network in tests. A Repository a test needs is built inside the test run (D-22).
- A line that says "for any generated input" is a property test (proptest).
- Before asking for a code review, break your own code one change at a time, with a small script where there are many rules, and see a test fail each time. A change that no test notices is a missing case. The reviewer does the same (`development/review/reviewer-brief.md`, Mutations).
- When you estimate a pull request, count test cases, not rules. Tests have often come to two to three times the first guess.

**Looking at it in the real program**
- In a cloud container the program runs on a virtual screen. As root: `apt-get update && apt-get install mesa-vulkan-drivers xdotool libxkbcommon-x11-0 openbox xvfb imagemagick`. Start `Xvfb` and `openbox`, and set `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json` and an absolute `ORRERY_DATA_FOLDER` of your own. `run.sh` is for the Mac only. Here it is `cargo build --release --locked -p app`, about four minutes the first time, then `target/release/orrery` with `DISPLAY` set.
- To open a Pull request without the folder chooser, which only macOS has, put `recent.json` in that data folder: `{"repository":"/path","pull_request":{"base":"<40 hex>","head":"<40 hex>"}}`, in lowercase. Only `head` chooses what opens, but `base` has to be there.
- `xdotool` moves the mouse and presses keys, and `import -window root` takes a picture.

**Logging**
- Each command, and each stage of opening a Pull request, writes one structured log line with its duration.
- Logs carry no text from the opened Repository beyond paths and names, and no Narration.

**Git**
- One story, one branch `story/<ID>-<slug>`, one worktree. A chain of pull requests is allowed under one plan.
- Commits `<type>(<ID>): <what>`, type in plan, backlog, test, feat, fix, refactor, docs, chore.
- Every pull request is squashed into one commit on `main`, with a message from `development/merge-message-template.md`. Nobody pushes to `main` by hand, and nobody force-pushes it. Never disable or cancel CI.

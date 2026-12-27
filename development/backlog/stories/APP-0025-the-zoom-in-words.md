---
id: APP-0025
context: app
epic: APP
title: The zoom in words, and floors with nothing on them
type: shell
wave: 21
branch: story/APP-0025-the-zoom-in-words
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/look/**"
  - "crates/app/examples/**"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0019]
decisions: [D-95, D-129, D-136, D-138, D-140]
blocked_by_oq: []
acceptance:
  - "A reader for the blind hears the way there, such as `You are in Polyphony › Counterpoint › calls.rs`, then each thing on the floor you are on, in the order of the World, and nothing else"
  - "A thing is its kind in words, its name and what happened to it: `application`, `library`, `package`, `shared packages` or `root`; `file of code`, `file of tests` or `document`; `function` or `test`; then `new`, `removed`, `its code changed`, `only the comment above it changed` for a Function of a File of code, `changed` for a test, a File without changed code and a group, or nothing if it didn't change"
  - "After that comes `in this step`, or `in step 2` or `in steps 2 and 3` if the current one doesn't have it; `left out` where its pin is grey; and `not in this version` for what is a dashed outline"
  - "On an empty floor stands one line, and a reader hears it: `No functions drawn here` in a File and `No files drawn here` in a group, each with the count of what is left out if there is any, such as `No functions drawn here: 12 tests didn't change`, `Nothing here yet` in a Function, and `Nothing to show` for a System without groups"
  - "The selected thing is the one that the reader is on"
tasks:
  - "The words for a reader"
  - "The empty floors"
---

## Intent
Whoever can't see the map learns from it what others see, and nobody wonders whether an empty floor is a fault.

## Interface
Part of the view of APP-0019, which has the way there and the floor you are on already.

## Notes
- Split from APP-0019 by its plan review: the map's looks and its words share only the list of things.
- `strata/reader.rs` and `strata/words.rs` do this for the old map. The World knows less of a Function than the Scene: not whether its signature or its body changed, and it says of every test, and of every File that isn't code, only that something other than code changed (D-140). If `look::words` can say it better, the World would have to carry it, and that is a CORE change for the plan to weigh.
- Odd characters in a name stand as `panels::letters::told` writes them.
- Until APP-0023 a Function's floor is empty.

## Out of scope
What a reader hears when you move (APP-0020). The line under the map (APP-0021).

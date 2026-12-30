---
id: SVC-0015
context: service
epic: SVC
title: A moved Function is opened beside where it came from, and named so
status: done
type: shell
wave: 28
branch: story/SVC-0015-a-moved-function-opened-and-named
model_tier: mid
paths:
  - "crates/service/src/open/**"
  - "crates/service/src/api/**"
  - "crates/service/tests/**"
  - "crates/service/examples/real/**"
  - "crates/app/src/look/**"
  - "crates/app/src/touched/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/zoom/**"
  - "crates/app/src/shell/window.rs"
  - "crates/app/src/wire/mod.rs"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [CORE-0020, SVC-0014, APP-0031, PLAT-0010]
decisions: [D-11, D-53, D-74, D-94, D-95, D-121, D-146, D-149, D-150, D-164, D-165, D-171, D-176, D-183, D-192, D-199, D-206]
blocked_by_oq: []
acceptance:
  - "Opening publishing of a built Pull request like #710 gives its steps compared with those of publishPage, in the places that CORE-0012 gives: of the 18 on its floor nextPageIndexQuestion, generationOf, gate and stop !== undefined are only in the head, with the input gate, and the other 14 are the same; Before has those of publishPage and its name, in the row above the map, in the words below it, for a reader and in the code beside it; following a value on Before leads through publishPage"
  - "The list, the row in the diff, the words below the map and a reader say it in the words of D-183, for one that was moved and for one that is a copy; the list of Steps and all counts are as before"
  - "A moved Function in which only a constant or a left-out call is another says something that isn't drawn here changed, in the window and for a reader"
  - "check-real.sh --inside on Commit 4740416 prints publishing compared with publishPage, with those 14 the same"
  - "If the old Function can't be taken apart, the new one opens as it does today, all new, and the words still say where it came from, and Before is as today"
  - "Only Files with a new Function and at least one in the base are read for this, once for an open Pull request; a File over the limits of D-74 or that can't be read has no origins, and opening goes on"
  - "What is kept of an opened Function tells two that come from the same one apart, and stays within the 128 MB of D-165"
  - "An old name with marks that turn text around, or with 1,000 letters, is shown as any other name from the Repository is"
  - "Opening #538 and #710 on the Mac mini takes at most 50 ms more than before"
tasks:
  - "Reading and keeping the origins"
  - "The compared answer"
  - "The words in the window"
---

## Intent
When you open the map of a moved Function, what is orange is what changed in it, and the window says where the rest came from.

## Interface
`service.inside(&BlockId)` as today, with an answer whose `compared_with` names the Function of the base. The opened Pull request has `origins` beside its World and its list of what was touched: where each new Function came from. The map, the list and the diff read them there.

## Notes
- If the plan finds it larger than three pull requests, the words in the window become a story of their own.
- What Claude's tools say stays as it is (FU-0170).
- FU-0176 is this story's: a built Repository whose head deletes a File of code and adds a Package, given to `agree` in `crates/service/tests/touched.rs`.
- Two small tests are missing in the example `real`, found in the code review of PLAT-0010's second pull request, and this story changes those files: that `check_functions` prints the reasons and the times, and that a written Function which opened in part doesn't count as opened.
- `development/threat-model.md` has nothing new to say: the same bytes are read, within the same limits. The plan checks that.

## Out of scope
The rule (CORE-0020). Following a value through the Function.

---
id: APP-0010
context: app
epic: APP
title: The current Step on the map
status: done
type: shell
wave: 13
branch: story/APP-0010-the-current-step-on-the-map
model_tier: mid
paths:
  - "crates/app/src/strata/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/look/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0009]
decisions: [D-54, D-61, D-73, D-85, D-86, D-102, D-111, D-112, D-116]
blocked_by_oq: []
acceptance:
  - "In #565 at Step 1 the Blocks of counterpoint, calls.rs, claims_for_routed and claims_for_call have the number 1 on their corner and the filled look of a change, and no other Block has a number. At Step 2 counterpoint has the number 2, the other three have none, and all four have the top of an untouched Block and keep the outline they had at Step 1"
  - "At Step 2 every Files Block of a test, each of its Functions and the Packages they are in have the number 2, and at Step 3 those of the paper trail the number 3; the tops and outlines of tests, paper trail and removed Blocks are as before at every Step"
  - "At every Step claims_for_call has the word comment above its name and an outline of long dashes, 8 and 3, and claims_for_routed has neither. Where word and name don't fit together, even with an outline 2 wide, the name stands alone, with the dashes, and so it does where something covers a part of the two together but not of the name. A hidden one has the word hidden and the look of hidden alone"
  - "Drawn in shades of grey, these six Functions of code differ from each other by a word, a number or the style of a line, also where names are left out and outlines are 2 wide: body changed, comment changed and hidden, all in the current Step; body changed and comment changed, in another Step; and removed"
  - "Below the map and in the accessibility tree every Block of the current Step ends with in this step, on all three Plates, such as claims_for_routed, body changed, hidden, in this step, and no other Block does"
  - "A number is left out where something in front covers its corner, but for the selected Block. Where the far or the left edge of its top is shorter than 14 on screen, a Block has a dot in place of the number, as wide as the shorter of the two is long and on its own top, but for the selected one. In the first view of #565 no Block has a dot at 580 or at 280 wide, and a name keeps its place and size whether or not its Block has a number"
  - "The legend says code changed, in this step and code changed, in another step beside the other four. What doesn't fit in one row goes on in the next, and nothing of it is cut or covers the map in a pane 580 wide or 280 wide"
tasks:
  - "The looks: filled or not, the number on all three Plates, the word comment"
  - "The legend in rows"
  - "The design page and the stored images"
---

## Intent
You see on the map where the code you are reading belongs: which Package, which File, which Functions. Today the map looks the same in every Step but for a number on its Files. That place is what the mental picture is made of, so it is there before you walk #565 at HUMAN-04.

## Interface
`InStep`, made from the Scene and `CurrentStep`, tells whether a Block belongs to the Step, by its parents (D-61), and which Packages have changed code in it.

## Notes
- The test of the window at a9adaaa found that the map looks the same in every Step, and that `claims_for_call`, of which only the comment changed, looks like `claims_for_routed`, whose body did.
- D-111 has the rule and why it doesn't mix with hiding. Hidden means that you left a change out; in another Step means that you aren't there.
- `counterpoint` has a File in Step 1 and a test in Step 2, so it has a number in both. It is filled only where its code is.
- Every Function on the map is one that changed, so none of them is untouched.
- Nothing changes in the Core: a Function's state has `FunctionEdit::DocOnly`, and its parent is its File.
- The legend takes about 760 in one row. So it has two rows in the 580 of the design and more in 280, which is what the map has in the smallest window (`places` in `shell/window.rs`). Its height is fixed today (`ABOVE`), and the map gets less.
- The stored images change. Look at each one by eye.
- Two pull requests: the numbers and the words, then the looks with the legend.

## Out of scope
Going between the map and the diff (APP-0011). Lines between a Block and what it breaks into (FU-0004). A comment inside a body, which counts as a change of the body. What a Function reaches (1b).

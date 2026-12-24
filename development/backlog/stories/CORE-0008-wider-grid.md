---
id: CORE-0008
context: core
epic: CORE
title: The wider grid
status: done
type: domain
wave: 3
branch: story/CORE-0008-wider-grid
model_tier: mid
paths:
  - "crates/core/src/map/**"
  - crates/core/tests/map.rs
depends_on: [CORE-0005]
decisions: [D-11, D-34, D-51, D-61, D-65, D-68, D-70, D-76]
blocked_by_oq: []
acceptance:
  - "Packages stand five to a row and Files and Functions three, and for the fixture of CORE-0005 with a sixth Package the position and size of every Block equal D-70's values as written in the test; the sixth starts the second row"
  - "Every sheet is 800 wide and as deep as its own rows, and one with no Block is one row deep; with 33 Packages, ten Files and eight Functions the sheets are 630, 360 and 366 deep and lie at 1,319.8, 499.0 and 0, to one decimal"
  - "Heights are held between 0.75 and 30: a Package of 11,825 Rust and TypeScript lines is 11.825 high, a File of 526 lines 13.15, a Function of 30 lines 7.5, and an empty File 0.75"
  - "A label is one line or two. repertoire-wasm is repertoire- and wasm; the test name that starts given_a_token_allowing and ends are_the_routed_motifs is given_a_token_ and …the_routed_motifs; a Function name of 30 letters with no joint breaks after the 20th; a name exactly as long as its line stays on one; a name that ends in a joint keeps its end, so its second line is never an ellipsis alone; the full name or path is kept beside each"
  - "Among Packages @polyphony/fugue, @polyphony/counterpoint and the crate counterpoint, the labels are fugue, then @polyphony/ and counterpoint on two lines, then counterpoint; a scope that only one Package has is cut like any other name; where a scope is kept, @long-organisation/ is @long-organis… and a name after it of over 14 characters is an ellipsis and its end, by D-70's rule for a second line; two Packages with one full name do not make each other keep their scope, and @a/, a scope with nothing after it, is a name like any other"
  - "A Packages Block that is Changed says which Kinds of File changed in it and is drawn as the first of code, tests and paper trail: one with a code File and a test File says both and is drawn as code; a Removed one says its Kinds too and is drawn as Removed; an Untouched one says none; a File counts with the Kind its own Block has, also in the Package it was renamed out of"
  - "No two Blocks on one Plate overlap and none reaches past its sheet, for any generated input of up to 200 Blocks"
  - "The order of the Blocks, the slots, the ids, the parents and every refusal are as before: in the tests of CORE-0005 only positions, sizes, heights, labels and a Package's state are given new values, and those for the ids, the slot table and the refusals pass unchanged"
tasks:
  - "The grid, the sheets and the heights"
  - "Labels on two lines"
  - "The Kinds of a Package"
---

## Intent
Every name on the map can be read, and a Package shows at a glance whether its code changed or only its tests or its documents. Stephen saw this arrangement with real names and likes it.

## Interface
`lay_out` keeps its signature. A `Label` gives its lines and its full text. `PackageState` gives the Kinds. The word “removed” is not in the label: the window writes it from the state, on a line of its own.

## Notes
D-70 has the numbers and the rule for cutting a name, and `development/design/ui-spike-map-better.png` is what it looks like. The code that drew it is in commit 14e2876, `spikes/ui/src/scene.rs`; it knows the one scope by name, never has to cut a scope, and has no Removed Package, no deleted File and no empty sheet. A scope is shared if two or more of the npm Packages drawn have it, and two names are equal if they are once every shared scope is off. D-76 has the cases D-70 does not mention. The Kinds of a Removed Package are those of the Files that were in it. A sheet still starts at (-10, -10), so Packages have a margin of 10 on the left and none on the right. That stays: it is how the image Stephen liked was drawn, and an even gap would shift every Block for nothing anyone reads. This is the story that FU-0016 waits for: its missing test comes with this one, with the height it has on the new scale. The tangent of 50 degrees is a constant in the code, so that the numbers are the same on every machine. A stored slot is only a number, so the state file is not touched.

## Out of scope
The camera, and the thin dark edge of an untouched Block (APP-0002). Which File belongs to which Package (FU-0004).

---
id: APP-0001
context: app
epic: APP
title: "Spike: prove the interface stack"
status: done
type: spike
wave: 2
branch: story/APP-0001-ui-spike
model_tier: mid
paths:
  - "spikes/ui/**"
  - "development/gate/**"
  - development/design/ui-spike.md
  - development/design/ui-spike-map.png
  - development/design/ui-spike-map-better.png
depends_on: [PLAT-0009]
decisions: [D-11, D-19, D-23, D-28, D-43, D-51, D-65]
blocked_by_oq: []
acceptance:
  - "A window draws D-51's real grid for #565: its 33 Packages, ten Files and eight Functions, each labelled by its real name under D-51's rule, and beside it a 200-line diff with added and removed lines; an image of it at 1440 by 900 is kept in development/design/ for Stephen to see"
  - "Its test renders that window with no display attached and matches a stored image, in the gate's container and on the CI runner"
  - "A test finds the Next step button through the accessibility tree and activates it"
  - "The spike prints the 95th-percentile frame time, with vsync off, over 600 frames of a map of 300 Blocks with 60 labels; run on Stephen's Mac mini it is under 16 ms"
  - "It also prints, as a number to report and not a limit, the 95th-percentile frame time over 600 frames of a steady zoom through 3,000 Blocks on which every label in view is laid out again at a new size on every frame, run on the same machine, and how many labels were drawn"
  - "A one-page note records both frame times and the machine, cold and warm build times and the spike's line count"
  - "The last pull request records the outcome as a decision and deletes spikes/ui/; a fail goes to Stephen, and APP-0002 does not start"
tasks:
  - "The window"
  - "The two tests, and the software renderer in the image"
  - "The run on the Mac mini"
  - "The note, the decision and the deletion"
---

## Intent
Everything in the window rests on one choice: Rust, egui and wgpu. This proves it can draw the map and a diff, and be tested with no display, before anything depends on it.

## Notes
- Throwaway code with its own manifest, outside the workspace. The gate runs its tests because PLAT-0009 runs every manifest under `spikes/`.
- Two pull requests: the spike, then the outcome and the deletion.
- The look to aim at is `development/design/pull-request-view.md`. Reaching it exactly is APP-0002's job.
- Whether the map can be read is the first thing to learn here. The pane is 580 wide and the grid 1,280, so a Block is about 63 pixels wide before perspective, and a label of 24 characters at size 11 needs about 158. If labels cover each other or can't be read, the note says so and shows one better arrangement beside it, such as larger Blocks, fewer columns, or labels only on Changed and selected Blocks. The decision that records the outcome then amends D-51. If CORE-0005 has merged by then, the outcome also asks the Orchestrator for a small CORE story that changes the layout to match, and APP-0002 waits for it. Stephen is shown the image.
- The names come from the manifests at `bafd109`, typed into the spike.
- An agent runs it on the Mac mini from the pushed branch (D-43). It first checks for the Rust toolchain there with `rustc --version`. Only if it is missing is there a task for Stephen, HUMAN-07: one command to install it, about 5 minutes, or his OK for the agent to do it. Until then the rest of the story goes on.
- `egui_kittest` renders through wgpu, so the image needs a software Vulkan driver. That it gives the same image locally and in CI is what the second line finds out.
- The zoom is measured because egui may be weak there, and it is cheap to find out while the window is being proved. In epaint 0.38.1, read on Dec 24, 2026, a glyph is kept in the atlas by its exact size in pixels (`text/glyph_atlas.rs`), so a label that changes size on every frame is drawn into the atlas again on every frame. When the atlas is more than 80% full, it and every laid-out text are thrown away at the start of the next frame (`Fonts::begin_pass`). Check this against the version the spike pins. If the number is over 16 ms, the note says so and names one way round it, such as a few fixed label sizes or labels drawn by wgpu. Scaling text that is already laid out, with `TextShape::transform`, is another such way, and is not what the number measures. It does not fail the spike, and commits the app to no zoom beyond the camera of APP-0002.

## Out of scope
Code that the app keeps.

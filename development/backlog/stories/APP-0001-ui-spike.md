---
id: APP-0001
context: app
epic: APP
title: "Spike: prove the interface stack"
type: spike
wave: 1
branch: story/APP-0001-ui-spike
model_tier: mid
paths:
  - "spikes/ui/**"
  - "development/gate/**"
  - development/design/ui-spike.md
depends_on: [PLAT-0001]
decisions: [D-11, D-19, D-23, D-28, D-43]
blocked_by_oq: []
acceptance:
  - "A window draws 300 Blocks on three Plates with 60 labels, and beside it a 200-line diff with added and removed lines"
  - "Its test renders that window with no display attached and matches a stored image, in the gate's container and on the CI runner"
  - "A test finds the Next step button through the accessibility tree and activates it"
  - "The spike prints the 95th-percentile frame time over 600 frames; run on Stephen's Mac mini it is under 16 ms"
  - "A one-page note records the frame time and the machine, cold and warm build times and the spike's line count"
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
- Throwaway code with its own manifest, outside the workspace. The gate runs its tests because PLAT-0001 runs every manifest under `spikes/`.
- Two pull requests: the spike, then the outcome and the deletion.
- The look to aim at is `development/design/pull-request-view.md`. Reaching it exactly is APP-0002's job.
- An agent runs it on the Mac mini from the pushed branch (D-43). The Rust toolchain may be missing there; installing it needs Stephen's OK first.
- `egui_kittest` renders through wgpu, so the image needs a software Vulkan driver. That it gives the same image locally and in CI is what the second line finds out.

## Out of scope
Code that the app keeps.

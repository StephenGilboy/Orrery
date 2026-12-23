### D-54 Keys, focus and movement in the window [ENGINEERING 2026-12-23]

The window has three panes: steps, map and diff. Tab moves between them and through their controls, and the steps pane has the focus at first. Left and Right move between Steps when the steps or the diff pane has the focus, and all four arrows move between Blocks when the map has it. Camera moves are instant in slice 1a, for everyone. What changed is told by a word or a line style as well as by colour. The look is in `development/design/pull-request-view.md`.

*Why:* The drafts gave the arrow keys two jobs in one window. egui offers no reading of the system's reduced-motion setting that I know of, and with no animation there is nothing to reduce.

*Way back:* Add animation with a setting beside it.

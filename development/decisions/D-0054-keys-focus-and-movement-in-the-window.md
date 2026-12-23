### D-54 Keys, focus and movement in the window [ENGINEERING 2026-12-23]

The window has three panes: steps, map and diff. Tab moves between them and through their controls, and the steps pane has the focus at first. Left and Right move between Steps when the steps or the diff pane has the focus, and Up, Down, Page Up and Page Down scroll the diff when it has it. When the map has the focus, all four arrows move between the Blocks of a Plate, and Page Up and Page Down go to the Plate above or below: to the Block last selected there, else to its first Changed Block, else to its first. The selection starts on the first Files Block of the current Step, or on the first Systems Block if there is none. A diff line too long for the pane wraps, with its sign on the first row only. Camera moves are instant in slice 1a, for everyone. What changed is told by a word or a line style as well as by colour. The look is in `development/design/pull-request-view.md`.

*Why:* The drafts gave the arrow keys two jobs in one window, and no way off a Plate. Left and Right move between Steps in the diff pane too, so it can't also scroll sideways. egui offers no reading of the system's reduced-motion setting that I know of, and with no animation there is nothing to reduce.

*Way back:* Add animation with a setting beside it.

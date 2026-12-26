---
id: FU-0095
picked_up_by: ""
status: "open"
---

egui spreads a turn of the wheel over some frames, about a tenth of a second. If you turn it over the diff and select a Block on the map before that is over, the diff goes to its lines and then scrolls on a little, 3 or 4 changes in the case that the first code review of APP-0011 tried. While the diff is being read, the same turn calls the selection off (D-117), although it was made before it.

It takes a press on the map with the pointer still over a diff that is moving, so it is unlikely by hand, and the same press again brings the lines back.

What settles it: in `lines` of `crates/app/src/panels/diff.rs`, take no wheel in the pane until a turn that is newer than the selection. egui keeps what is left of a turn to itself, but `InputState::time_since_last_scroll` says how old the turn is. Worth doing if HUMAN-04 or a later test finds it.

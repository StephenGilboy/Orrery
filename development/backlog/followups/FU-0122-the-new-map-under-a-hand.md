---
id: FU-0122
picked_up_by: "APP-0021"
status: "open"
---

Nobody has moved the new map with a hand yet, and no screen reader has read it. APP-0020's tests give egui the events that a hand would make. These they can't settle, on a Mac:

- Whether two fingers, what macOS sends after they are lifted, a pinch and a Magic Mouse come as D-150 has them, and whether a wheel zooms too fast or too slowly.
- Whether a move feels right, also with less motion asked for in the System Settings.
- Whether VoiceOver says by itself where you are after each move, and goes in with a press on an item.

Two things nobody would miss until then: APP-0021 calls `Zoom::show_way` above `Zoom::show`, and `Zoom::reduce_motion` with `zoom::wants_less_motion()`, which only the example does today.

It waits because a window can only open on the Mac mini once Stephen has unlocked it.

What settles it: `zoom CHECKOUT COMMIT EMPTY_FOLDER walk`, which opens a window with the map and the way there above it, by hand and once with VoiceOver, before APP-0021 puts the map in Orrery.

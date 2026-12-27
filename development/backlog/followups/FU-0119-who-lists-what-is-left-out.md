---
id: FU-0119
picked_up_by: "APP-0021"
status: "open"
---

On the new map a pin is grey if every change of the current Step in its thing is left out (D-138). For a File that takes the changed lines outside every Function into account, which the World doesn't have. So `app::zoom` is given the ids of those things, Functions, Files, groups and the System, and works nothing out (plan review of APP-0019).

It waits because nothing is left out before the map is in the window.

What settles it: APP-0021 says where that list is made. By D-11 that isn't the window: the Core knows a Step's changes and which are hidden (D-73), so a query of `service` beside the diff is the likely place, and APP-0021's paths would need it.

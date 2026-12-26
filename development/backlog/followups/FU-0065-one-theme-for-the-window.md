---
id: FU-0065
picked_up_by: "APP-0005"
status: "done"
---

egui draws all letters a little thinner under its light theme than under its dark one, and it follows the theme of the system unless it is told not to. So the same window looks different on two Macs (found in APP-0003). All stored images, of the map and of the panes, are made under the dark one, which egui takes when the system says nothing.

The window should set one theme for good, and `Theme::Dark` is the one that the stored images show. The colours don't change with it, since they come from `app::look`.

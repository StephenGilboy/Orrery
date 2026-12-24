### D-71 Rust, egui and wgpu pass the spike [ENGINEERING 2026-12-24]

APP-0001 passed, so D-28 stands and APP-0002 can build on it. What the app takes over:

- wgpu draws the map into a picture of its own, with depth and smooth edges, and egui shows it in its pane.
- Images are stored as the gate's software driver draws them, and compared exactly, smoothed edges too (FU-0020). The drivers stay in the gate's image.
- All labels of a frame share one font size, or a few fixed ones.

*Why:* On Stephen's Mac mini 95 of 100 frames took under 16 ms: at most 7.52 ms with 300 Blocks and 60 labels, which is an upper bound, since frames seem to have waited for the screen, and 10.98 ms on a zoom through 3,000. The window was tested with no display, and its images matched in CI. `development/design/ui-spike.md` has the rest. Not measured: a screen at twice the scale.

*Not settled here:* D-51's grid can't be read with real names. D-70 will change it, once Stephen has said what he thinks of the other arrangement. APP-0002 waits for that.

*Way back:* The one of D-28.

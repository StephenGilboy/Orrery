---
id: FU-0020
picked_up_by: "APP-0002"
status: "done: APP-0002, which compares the decoded pixels"
---

`egui_kittest` 0.38.1 passes over pixels that differ only in the smoothing of an edge, whatever the tolerance, so a change to the edges of text and lines can slip by. APP-0001's test compared the two PNG files byte for byte first (`spikes/ui/tests/window.rs` at 14e2876), and APP-0002 should too. It should not copy that test's message, "only smoothed pixels differ": the same pixels saved as other bytes give it as well. Compare the decoded pixels instead, or word it so that both are true.

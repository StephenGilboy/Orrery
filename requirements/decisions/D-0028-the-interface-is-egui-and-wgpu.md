### D-28 The interface is egui and wgpu [DECIDED 2026-12-23]

The interface is all Rust: egui for the panels and wgpu for the map. Confirms D-19. The spike APP-0001 must still pass. If it fails, the choice comes back to you.

*Why:* Your pick. Interface tests run inside cargo test with image snapshots, and agents can read the interface tree.

*Way back:* Tauri with a web view. D-11 keeps the switch to the app crate.

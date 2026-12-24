---
id: FU-0019
picked_up_by: "APP-0002"
status: "open"
---

CI keeps nothing between runs, so every check builds each dependency again. With egui in it, for APP-0001's spike, the check took between three and just over four minutes. In the slowest, 4 min 11 s, building and testing the spike was 1 min 48 s. The runs just before it took about two minutes. Deleting the spike takes that away, and APP-0002 brings egui back for good, in the workspace, where `lint`, which runs clippy, checks it as well as `tests`. It waits until egui is in the app. APP-0002 settles it: keep the compiled dependencies between runs in CI, without letting one pull request change what another's check runs, or say why not. The workflow is an owner path, so a change to it waits for Stephen.

### D-52 The app's data folder [ENGINEERING 2026-12-23]

On macOS the folder is `~/Library/Application Support/Orrery`. It holds `recent.json`, which names the last Repository and the last Pull request; `narrator.sock`; and `repositories/<key>/` with `cache.sqlite` and `state.sqlite`. The key is the first 32 hexadecimal digits of the SHA-256 of the checkout's canonical path. One function in `service` gives the folder, so the app and the server for the Narrator agree. Tests pass a folder of their own. All of it can be read by its owner only.

*Why:* D-32 gives each Repository two files and does not say how a Repository is told apart, or where “the last Repository” is kept, which belongs to no Repository.

*Way back:* Moving a checkout starts a new folder. A later story can offer to carry the old one over.

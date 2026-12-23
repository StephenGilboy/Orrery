### D-52 The app's data folder [ENGINEERING 2026-12-23]

On macOS the folder is `~/Library/Application Support/Orrery`. It holds `recent.json`, which names the last Repository and the last Pull request; `narrator.sock` and its lock file `narrator.lock`; and `repositories/<key>/` with `cache.sqlite` and `state.sqlite`. The key is the first 32 hexadecimal digits of the SHA-256 of the checkout's canonical path. The module `folder` in `service` gives the folder, so the app and the server for the Narrator agree. The variable `ORRERY_DATA_FOLDER` names another one, for a rehearsal (MCP-0003), and tests pass a folder of their own. Every folder is made with mode 0700, and one found with a looser mode is set to it before anything is written there.

*Why:* D-32 gives each Repository two files and does not say how a Repository is told apart, or where “the last Repository” is kept, which belongs to no Repository. The socket is safe from other users only because its folder is closed to them before it is made.

*Way back:* Moving a checkout starts a new folder. A later story can offer to carry the old one over.

### D-91 Where the data folder is and how it is closed [ENGINEERING 2026-12-25]

**Where.** `ORRERY_DATA_FOLDER` names it if it is set. A value that is no absolute path is refused, an empty one too. Without the variable it is `Library/Application Support/Orrery` in the home folder, on every system.

**Closed.** Each folder is made with mode 0700, those above it that were missing too. A folder of ours that is found with any other mode is set to 0700 before use. One that was there above the data folder keeps its mode.

**Links.** The data folder may be a link: it is followed, and the folder behind it is closed. A link in place of `repositories` or of the folder of a Repository is refused.

**The key** of a Repository is made from the bytes of the checkout's canonical path, by `sha2`.

Adds to D-52.

*Why:* The app and the server for the Narrator start in different folders, so a relative path would mean two places. To fall back in silence would let a rehearsal write into the real data. One place on every system means that what CI tests is what macOS runs. Somebody else could have put a link into a folder that was open to them.

*Way back:* It is all in `service::folder`. Another place or key starts new folders.

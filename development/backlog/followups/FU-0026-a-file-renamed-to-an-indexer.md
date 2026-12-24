---
id: FU-0026
picked_up_by: ""
status: "open"
---

No Indexer reads `.js`, so when `lib.js` is renamed to `lib.ts` with an edit, every Function in it reads as added, most of them with +0 −0 (CORE-0006). Without an edit none does (D-75). A Snapshot doesn't say which Files no Indexer has read. If it did, a File read on one side only could give no Function changes, or say why. It waits for a real case; settle it with open question 7, when Function matching is taken up again.

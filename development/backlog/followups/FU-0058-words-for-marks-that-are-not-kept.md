---
id: FU-0058
picked_up_by: "APP-0008"
status: "done"
---

SVC-0003 (D-92) brings two things that the window has no words for. They go with those of FU-0055.

- The warning `EventsUnreadable { opened, others }`: some of what is stored of this Pull request can't be read. `others` are marks, Narrations and Marker moves, and they are gone. With `opened`, a mark can be shown that shouldn't be, or be missing. That count stays at every opening, because nothing replaces an Opened. The count of the others goes down as each is set again.
- `CommandError::NotKept`: Understood or Narration can't be stored, so it is refused. If the state file couldn't be used when the Pull request was opened, or was set aside since, that lasts until the Pull request is opened again. If one write failed for another reason, such as a reader that held the file for five seconds, the next can work.

`StateUnusable` doesn't always mean that marks are lost. If only the places of the Packages couldn't be stored, marks are kept all the same. A `NotKept` is what tells you that they aren't.

A Marker that can't be stored moves without a word to the caller. The log says `not kept`.

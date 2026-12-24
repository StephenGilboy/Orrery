---
id: FU-0006
picked_up_by: ""
status: "open"
---

A Function that has a body and is written on one line has no signature, so a change to its parameters shows as a body change (D-47). Of 50 one-line TypeScript Functions that changed in 400 Commits of Polyphony, about 20 changed before the arrow or the brace. To tell the two apart, a Function would have to say at which column its body starts, and CORE-0006 would need the text of the line and not only its number. It waits because #565 has none. Settle it with open question 7, when Function matching is taken up again, or sooner if HUMAN-04 shows a wrong label.

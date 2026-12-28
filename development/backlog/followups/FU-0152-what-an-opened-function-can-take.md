---
id: FU-0152
picked_up_by: "SVC-0009"
status: "done: SVC-0009 (D-171)"
---

SVC-0008 keeps the Functions that were opened up to 128 MB by an estimate of 75 bytes for each byte of the Function (D-165). The code review of #225 measured 145 for a Function made for it, with 65,600 inputs that all differ between the two Commits, so the 128 MB can be about 250 MB. Real Functions come nowhere near. The review also found that no test holds the limit to the number: with 129 million all of them pass.

What settles it: SVC-0009 adds what the places take to the same estimate. There it corrects the number for a byte in the code and D-165, or lets the lists give back the room that they don't use, and has a test for the 128 MB.

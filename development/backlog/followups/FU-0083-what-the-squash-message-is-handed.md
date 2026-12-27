---
id: FU-0083
picked_up_by: "PLAT-0004"
status: "open"
---

`build-merge-message.py` and `lib/verdicts.py` (PLAT-0007, D-110) judge what they are handed. The merge script gathers it, and these points decide whether that is worth anything:

- **Which commits.** `story.md`, `plan.md` and `notes.md` as they are on the head; `notes-before.md` as it is on `main`. `decisions-added` are the decision files that the pull request adds, in both homes. `trailers` are the attribution lines of the branch's own commits.
- **An empty `notes-before.md`** means that `main` has no notes for the story. It also switches off two checks: that what is told is new, and that the review is. So "not on `main`" and "could not be read" have to be told apart, for instance by listing the tree first.
- **What is not checked here:** that the last code review's commit is the head but for what may follow it, which is the merge script's own rule, and that the plan's APPROVE came before the first test (FU-0003).
- **Whose script.** It has to run as it is on `main`, since a pull request can change it. FU-0079 says the same of the scope check.
- **Known and left** (from the code review): a review written inside the YAML front matter of the notes is read as one; a deeper heading below `#### Not checked` ends the list; an address or a session link in an unusual spelling passes. An exit 1 without a line means that the script itself failed, and has to count as a refusal.
- **The output** can go to GitHub as it is: `subject.txt` is the title with the number, and `body.txt` the rest.
- **Small gaps from the third code review:** no test holds a new item that is the last of its section under a line that ends in a colon, though the code keeps that line. Such a line in bold, or as a heading, is left out of the message. A heading in words of its own behind a list mark, such as `- ### The verdict is CHANGES`, is passed over; the exact form is refused there. A line of a review that starts like "#118 went through CHANGES" is refused.
- **Pull requests with documents only** are refused, since they hold no build and no code review of their own: a State pull request, or one that only adds a story. The merge script needs another way for them.

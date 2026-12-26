### D-103 What the window says when something went wrong [ENGINEERING 2026-12-26]

What the window does with the warnings of an opened Pull request and with the last run, where the design page and earlier decisions say nothing. Each is the plainest choice, for you to change once you have used the app.

**One sentence at a time** stands between the bar and the panes, with the button `Dismiss until the next start` and how many more there are. A state file that can't be used comes first, then what can't be read of this Pull request, then the files that were moved aside. With nothing to say the panes have all the room.

**What is dismissed** is remembered until Orrery ends, and never stored.

| Sentence | Dismissed for |
| --- | --- |
| A file was moved aside | that Repository's folder and that file |
| The state file can't be used | that Repository's folder and that reason |
| Something can't be read | that Repository's folder and that Pull request, as long as neither number is higher than the lowest since |

Each opening brings this up to date for its Repository. What it has no such sentence of is forgotten, so that it is told if it comes back; of what can't be read, only that of the Pull request which opened. If the state file can't be used at that opening, nothing is brought up to date, because the other sentences can be missing then.

**What it doesn't tell apart.** The state file takes the lowest free number for a file that it moves aside. If you move one away and the next is damaged before any opening, it has the name that you dismissed (FU-0073). If the answer of a Pull request comes before that of its Repository, sentences of the Repository before can be told again too early.

**Marks.** `This change to your marks can't be kept. Opening the pull request again can help.` stands where every refusal does, for a mark that you set and one that you take back. The window isn't told of a Narration that can't be kept: Claude is, who sent it.

**A File without lines** says after the change, before the change, or, if it was there before and after, that it is one of the two. The Core doesn't say which.

**The diagnostics** take the place of what is below the bar. Escape and `Close` lead back, with the focus on `Diagnostics`, unless something else opened below meanwhile. A folder that you chose, a Repository that opened and a Commit that is opening close them. A Pull request that takes the place of the open one leaves them there, with the numbers of the new run. A text too long for its row is cut at its end, and at 10,000 letters in the accessibility tree.

Adds to D-54, D-92, D-94, D-95 and D-97.

*Why:* A sentence about lost marks that comes back at each opening would soon be passed over, and one that never comes back would hide the next loss. A panel over the panes would have to keep keys, clicks and Tab from what lies under it.

*Way back:* It is all in `app::shell`, but for the words of the panes. Nothing is stored.

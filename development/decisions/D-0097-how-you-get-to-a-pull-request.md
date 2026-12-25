### D-97 How you get to a Pull request [ENGINEERING 2026-12-25]

What the window does before and around the three panes, where D-54, D-92, D-95 and the design page say nothing. Each is the plainest choice, for you to change once you have used the app.

**The screens.** The first has one button, which opens the system's folder chooser. A Repository that opens leads to the list of its last 30 Commits, with a field for an id or `#` and a number. Choosing one leads to a screen that says what is opening, and that one to the Pull request, or back to the list with the reason. From the Pull request you can go to the list, and from there back to it, without opening it again. The Commits are read again each time you come to the list, and the selection stays on the same Commit.

**One thing at a time.** The window waits for one thing: a Repository, a search, or a Pull request. The next one you ask for takes its place, and so does going back.

| You | What was waited for |
| --- | --- |
| choose a folder | is given up. If a Pull request was opening, the list comes back and says which folder is opening |
| choose a Commit | is given up. The service drops an opening itself (D-92) |
| search | is given up. An opening is called off |
| go back to the open Pull request, or to the list from the opening screen | is given up. An opening is called off |

A failure or a found Commit that isn't waited for any more changes nothing.

**What opened all the same.** An opening can be done just before it is given up. The service has it open then, so the window goes by it:
- A Repository counts unless a newer one has opened. The reason why something else failed goes. It ends a search, and it closes a Pull request, open or opening, that was asked for before it. One asked for after it is in it already, because its start would have dropped a Repository that wasn't open yet.
- A Pull request counts unless anything newer has opened. If it isn't waited for and you are on the list or the opening screen, you stay there, and the list has a button to it. If you are on the Pull request that it takes the place of, it is shown at once, because the service refuses every command on the one before.

**The focus** is on the button of the first screen and of the opening screen, on the field of the list, and on the steps of the Pull request. After a failure it is where you chose. Escape on the opening screen goes back to the list. The list of Commits is one Tab stop, where the arrows and page keys select and Return opens; a click opens at once.

**Widths.** From 1,440 up the steps have 420, and the map and the diff share the rest as 580 to 440. In a narrower window they share what is left the same way, and the steps have 420 but never more than 40% of it.

**Words.** A Pull request is called by its number, such as `#565`, or by the first seven letters of its id if it has none.

| What | Words |
| --- | --- |
| First screen | `Orrery reads a git checkout on this Mac. It never changes it.` |
| A folder is no checkout | `/path is not a git checkout.` |
| A Repository can't be opened | `/path can't be opened: ` and the reason, or `something else was opened instead.` if it was called off by that |
| Something is asked for | `Opening /path`, `Looking for #565`, `Reading the commits` |
| Above the field | `Type a commit's id, or # and a pull request's number, or pick one of the newest` |
| No Commit | `This repository has no commit yet.` |
| The list can't be read | `The commits can't be listed: ` and the reason, then `You can still open one by its id.` If they are too large, the reason is `they are too large` |
| No Commit has the id | `No commit here has an id that starts with abcd.` If it is a number, then `For a pull request's number, write #1234.` |
| The id is too short | `An id needs at least four characters.` If it is a number, then the same |
| Several have it | `3 commits have an id that starts with abcd. Type more of it.` |
| No such number | `No commit in the history that is here has the number #12.` |
| The search was cut short | `#12 isn't among the newest commits. If it is an older one, you can open it by its id.` |
| Not a number after `#` | `#x is not # and a number, such as #565.` |
| No parent | `#12 can't be opened: there is no commit before it to compare it with.` |
| Nothing changed | `#12 can't be opened: it changes nothing that can be shown.` With problems, then `2 things were left out, the first in a/path: what happened.`, or `1 thing was left out, in a/path: what happened.` |
| Too large | `#12 can't be opened: the commit itself is over 2 MB.` |
| Called off by something else | `#12 can't be opened: something else was opened instead.` |
| Any other | `#12 can't be opened: ` and the reason |
| No folder chooser | `There is no folder chooser on this system.` |

**The chooser** is `rfd`, for macOS only. There it shows the system's own panel from our process. On Linux the same crate would start a program, so it isn't built there.

**The place of a problem** is a path as it is, and whoever shows it writes it as D-95 says.

Adds to D-54, D-92 and D-95.

*Why:* Late answers are normal, since an opening takes seconds and a search can. Going by one wait keeps the last thing you asked for on screen, and going by what has opened keeps the window and the service from showing two different Pull requests.

*Way back:* It is all in `app::shell`. Nothing is stored.

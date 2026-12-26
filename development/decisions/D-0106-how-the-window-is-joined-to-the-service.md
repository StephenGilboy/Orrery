### D-106 How the window is joined to the service [ENGINEERING 2026-12-26]

What joins the window to the service and the Narrator's socket, where D-92 to D-104 say nothing. What you can see of it is the plainest choice, for you to change once you have used the app.

**Threads.** The window never waits. Everything it asks for but a diff goes to one thread, in the order asked. That thread starts and calls off openings and runs the commands of the Walkthrough. Everything else, and the work of each opening, gets a thread of its own, since a checkout can block for good. If the system gives none, the thread that takes the asks does the work itself. A second thread reads the diffs, one at a time, and passes over all but the newest ask. A Repository that opens gets a new one. In a checkout that hangs, `Try again` waits behind the diff that hangs.

**Answers** wake the window. Before each frame, and while the window is hidden too, it takes all that have come, and then the newest state. Whatever the Narrator does shows that way, however much of it comes at once.

**A press on `Understood`** is about what the button showed when it was drawn last before the press. If the Marker goes to another Step before the press ends, also if it comes back, nothing is marked or cleared, and you press again. A Marker that has moved and is drawn before you press counts as seen. A key held down counts once on the three buttons of the steps.

**Return or a double click on the Block of a File** moves the Marker to its Step. On the current Step's Files, on Packages and on Functions nothing happens. The focus stays on the map.

**At the start** what was open last opens again, unless you have asked for something by then. If you go to choose a folder while it opens, it goes on until you have chosen one, which then takes its place. The list isn't shown on the way, and the Pull request is called by the start of its id until it is open. If it can't be opened, the list says why. A checkout that is gone leads to the first screen.

**If the socket can't be used**, `Claude can't connect: ` and the reason stands above an open Pull request, after what is about your marks. Dismissed, it doesn't come back until the next start.

**The end.** Closing the window and Cmd-Q remove the socket's file. Ctrl-C in the terminal, or a crash, leaves it. Nobody listens on it then, the Claude app is told that Orrery isn't running, and the next start replaces it.

**The window** starts at 1,440 by 900, or smaller if the screen is, and has egui's dark theme for good, whose letters the stored images show. egui's own shortcut that makes everything larger, Cmd and `+`, is off, since the buttons wouldn't fit the smallest window any more. No colour depends on it. On Linux the program is built for tests only, without the accessibility tree of the system, whose crates there can start programs.

Adds to D-52, D-54, D-85, D-92, D-95, D-97, D-102 and D-103.

*Why:* The service counts openings in the order they start (D-104), and the window goes by that order. A pool of threads would lose a place for good to each checkout that hangs. The Narrator can move the Marker at any moment, and only you may mark a Step, so a press can't be about a Step that you haven't seen. Catching Ctrl-C takes another dependency and gains nothing.

*Way back:* `app::wire`, `app::shell` and the steps pane. Nothing of it is stored.

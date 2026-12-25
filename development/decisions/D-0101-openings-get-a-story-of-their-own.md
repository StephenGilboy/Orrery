### D-101 The order of openings is a story of its own [ENGINEERING 2026-12-25]

SVC-0006, “Openings in the order they were asked for”, lets the service start an open apart from doing its work, so that opens count in the order they were asked for (FU-0068). It can start now that SVC-0004 has merged. APP-0005 waits for it and no longer has the path `crates/service/src/api/commands/**`.

Adds to D-40, D-92 and D-97.

*Why:* It was a part of APP-0005, which has the window, the socket and the script to start as well. The change is in how the service locks, so it is easier to review and to test there, without a window.

*Way back:* Give the path back to APP-0005 and retire SVC-0006.

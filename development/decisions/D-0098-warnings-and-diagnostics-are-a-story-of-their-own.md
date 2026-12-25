### D-98 Warnings and diagnostics are a story of their own [ENGINEERING 2026-12-25]

APP-0004 is split. It keeps the first screen, the list, choosing and opening a Pull request with its failures, and the window with the three panes, and it picks up FU-0031 and FU-0052. APP-0008, “Warnings and diagnostics”, has its lines on the diagnostics panel and on a state file that was moved aside, word for word, and FU-0055 and FU-0058. It comes after APP-0004 and after APP-0006, which changes the same files, and APP-0005 waits for it. That makes forty-two stories.

Adds to D-40.

*Why:* The plan review of APP-0004 counted five pull requests, and a story has three at the most. The warnings and the panel share nothing with choosing and opening.

*Way back:* None is needed. Nothing that was approved is left out.

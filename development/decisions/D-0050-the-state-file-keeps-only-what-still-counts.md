### D-50 The state file keeps only what still counts [ENGINEERING 2026-12-23]

For one Pull request, the store keeps only the newest Marker moved event, and for one Step only the newest Narration set and the newest of Understood set and cleared. The Core says which events a new one replaces, and the store removes them in the transaction that adds it. An Opened event is never replaced: it is what clears a mark whose Step changed (D-49). Folding what is left gives the same state as folding everything. Every event carries the time it was given, handed in by the caller. The socket serves at most four connections at once and answers each one's messages in order. Amends D-32.

*Why:* Any program running as you may send Narration and Marker moves, and each would add an event to a file that is never rebuilt. This way the file is bounded by the number of Steps and of the times they changed, which no message on the socket can cause, with no rate to tune. A time can't be added to an event later. The history of Marker moves has no use.

*Way back:* Keep every event, and add a limit per minute at the socket.

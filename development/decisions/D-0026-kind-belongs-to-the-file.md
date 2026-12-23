### D-26 Kind belongs to the File [ENGINEERING 2026-12-23]

Kind belongs to the File. A changed test function inside a code File stays in “What changed” and is flagged as a test.

*Why:* One rule per File keeps the totals equal to git’s. #565 has no such case, so nothing real has tested the other choice.

*Way back:* Split by Hunk in slice 1b.

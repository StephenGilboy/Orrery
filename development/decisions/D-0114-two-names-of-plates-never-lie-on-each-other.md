### D-114 Two names of Plates never lie on each other [ENGINEERING 2026-12-26]

A place for the name of a Plate is taken, beside what D-113 lists, where the name of a higher Plate already stands. The lower Plate's name then goes to the other corner, or is left out.

Adds to D-113.

*Why:* The code review of the first pull request of APP-0009 found angles where two names lay on each other by up to 7 points, so that neither could be read. With the map of #565 in a pane 580 wide, the name of the Functions Plate is left out at 6 more of 247 angles than before. The line below the map and the accessibility tree still have it.

*Way back:* One condition in `app::strata::labels`. Nothing is stored.

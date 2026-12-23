### D-51 Where things sit in the Scene [ENGINEERING 2026-12-23]

The Scene is in one unit, the one of the 140 by 80 Block. Systems are the top Plate, Files the middle and Functions the bottom, as on the Phase 1 board, with their sheets at heights 400, 200 and 0. Column c and row r put a Block's corner at x = 160c and y = 100r. A Systems Block sits at its slot: column slot mod 8, row slot div 8. On the other two Plates, Blocks fill the grid in order: by their System's slot, then path, then for Functions the first line. A File or Function that only the base has takes its place, and its lines, from the base. A label over 24 characters becomes its first 23 and an ellipsis.

*Why:* The interface computes no layout (D-11), so the Scene needs a height for each sheet and an order for every Block. The tallest Block is 120, which leaves 80 clear under the next sheet.

*Way back:* Change the numbers. Slots are stored, positions are not.

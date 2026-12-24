---
id: FU-0016
picked_up_by: "CORE-0008"
status: "done in CORE-0008: such a File is 2.5 high on the scale of D-70"
---

The height of a File on the map comes from its line count in the head, or in the base for one that the Diff deletes. No test has a renamed File that is shorter there than in the base, so a layout that takes the larger of the two counts for renamed Files alone passes every test. The last review of CORE-0005 found it. The code is right.

It waits because the code treats modified and renamed Files alike, and a test catches the same slip when it is made for both.

For the next story that changes `crates/core/src/map/`: add a case beside the modified File of 900 lines in `crates/core/tests/map.rs`. A File renamed from 900 lines in the base to 100 in the head is 10 high.

### D-191 What the 8 ms cover in the list of what was touched [ENGINEERING 2026-12-29]

1. The 8 ms of APP-0031 ("a frame with 2,000 rows and names of 1,000 letters takes at most 8 ms on the Mac mini") hold for every frame once the list is there: one that stands still, scrolls, opens or closes a Package, or has another Step come, with a screen reader and without. The worst measured was 7.06 ms, counted from the 21st frame. They don't hold for the first frame, in which the list appears.
2. The first frame may take about 33.3 ms, two frames of a screen with 60 a second. With those 2,000 rows it took 6.4 to 9.0 ms, and 16.4 ms once from a cold start. With 50,000 names of 1,000 letters of Packages that weren't touched it took 22 to 35 ms. Three of twelve runs were over those two frames (34.80, 34.47 and 33.75), and that is accepted.
3. Another width of the pane measures all names again and takes as long. That isn't accepted for good: FU-0178 has it.

*Why:* The 8 ms are there so that nothing stutters while you move. The first frame comes once, right after a Pull request was opened, which takes 0.2 to 0.8 seconds itself. In it egui makes the picture of each letter, and the list learns how many lines the names take. No Repository we know has near 50,000 Packages.

*Way back:* Measure only the names that are in view, as FU-0178 says, and strike point 2. `crates/app/examples/touched.rs` prints the first frame.

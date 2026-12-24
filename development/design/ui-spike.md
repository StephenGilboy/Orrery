# What the window spike showed

APP-0001, Dec 24, 2026. Rust 1.100.1, egui, eframe and egui_kittest 0.38.1, wgpu 30. The spike drew pull request #565 of Polyphony: its 33 Packages, ten Files and eight Functions, and 200 lines of its diff.

The code is gone from `main`; it is in commit 14e2876, under `spikes/ui/`. D-71 records the outcome for the stack. Whether the better arrangement below replaces D-51's is decided apart from it, as D-70.

**In short:** the interface stack draws the map and the diff, and can be tested with no display. On Stephen's Mac mini it is well inside 16 ms a frame. The map of D-51 can't be read, though. Another arrangement of the same Blocks can.

## Can the map be read?

| At 1440 by 900 | [As D-51 says](ui-spike-map.png) | [Better](ui-spike-map-better.png) |
| --- | --- | --- |
| Labels drawn | 51 | 51 |
| Wider than their Block | 49 | 0 |
| Taller than their Block's top | 51 | 0 |
| On another label | 45 | 0 |
| The middle of their Block's top is behind something | 13 | 0 |

**As D-51 says, no.** All three sheets are as deep as the Packages' and 200 apart. The image looks down at 21 degrees. There a Block's top is 10 pixels deep, less than a line of text, and the upper sheets already cover four Files and four Functions, among them both Functions whose code changed. At 30 degrees they cover all of both. At 10 degrees they cover none, but a top is under 5 pixels deep. At 15, 21, 30, 40, 50 and 65 degrees between 45 and 48 labels touch another. The map fills less than half the height of its pane.

**The better one** differs from D-51 in eight ways:

1. Packages stand five to a row, Files and Functions three.
2. A sheet is as deep as its own rows, and sheets are just far enough apart that none covers the next, seen from 50 degrees.
3. Heights are a quarter of D-34's. This is the price: a big Package still stands out, but two middling ones look the same.
4. A long name takes two lines, broken at a `-`, `_`, `.` or `/`. What is still too long loses its middle, not its end.
5. `@polyphony/`, which 21 of the 33 names share, is left off, but for `@polyphony/counterpoint`, since a crate is called `counterpoint` too.
6. A Package looks like the most telling Kind of its Files. By D-68 four Packages are Changed, and all four would be orange, though code changed in one.
7. “removed” has a line of its own.
8. An untouched Block has a thin dark edge, to part it from the one behind, and the camera turns 5 degrees to the side, not 7.

With only their first 23 characters, as D-51 keeps them, the names of the changed tests say nothing: four of the six begin with `given_a_token_allowing_` or `given_a_tool_of_another_`, two each.

**What neither shows:** which File belongs to which Package, and which Function to which File. You have to know the names. That is FU-0004.

**The diff** reads well. More than half of its changed Rust lines are longer than the pane's 58 characters and wrap, most of them once.

## Is it fast enough?

The 95th percentile of 600 frames, from the start of one to the start of the next, with vsync off and the whole window drawn, at 1440 by 900 pixels. On the Mac mini each is the slowest of four runs, two at ba46e73 and two at 08bbbb8:

| | Stephen's Mac mini | A cloud container, no GPU |
| --- | --- | --- |
| 300 Blocks, 60 labels, still | 7.52 ms (7.03 at best) | 24.5 ms |
| 3,000 Blocks, zooming in | 10.98 ms (10.76 at best) | 76.8 ms |
| Labels drawn in the zoom: least, middle, most | 23, 280, 3,000 | 23, 280, 3,000 |

The Mac mini has an Apple M4 with a GPU of 10 cores, macOS 27.0.1 and a screen of 2560 by 1440 at 144 Hz. The limit of 16 ms was for the first line, and it holds with half to spare. Read 7.52 ms as an upper bound and not as what the map costs: it is close to one refresh of that screen, 6.94 ms, while the middle frame is far shorter, so some frames probably still waited for the screen. The zoom needs no way round.

- **The slowest single frames** took longer: 10.6 to 26.4 ms in the still runs, one of them over 16, and 17.4 to 21.7 ms in the zoom. The middle frame took 2.1 to 3.8 ms.
- **In the zoom the CPU is what takes the time.** Alone it is 10.70 to 10.92 ms at the 95th percentile, nearly the whole frame, which points at laying out and drawing the text. The still map needs 1.62 to 1.77 ms of it.
- **Not measured:** a screen at twice the scale, such as a MacBook's, which has four times the pixels. This one is at one pixel a point.

**One trap.** egui keeps a letter by its exact size. All labels of a frame at one new size is what the zoom measures. When each label had a size of its own, as perspective would give it, 3,000 of them took more than a second a frame, all of it CPU. Whoever builds the zoom gives a frame one label size, or a few fixed ones.

## Can it be tested with no display?

Yes. The images are drawn by Mesa's software driver, now in the gate's image, and compared byte for byte. They were byte for byte the same in an agent's container and in the gate's, and matched on the CI runner too.

- wgpu draws the map into a picture of its own, with depth and smooth edges, and puts that in the pane. egui's own pass has neither, and in a test can't be given them. APP-0002 should do the same.
- The gate can't write beside the stored image. The test copies it to `CARGO_TARGET_TMPDIR` and compares there, so what was drawn ends up in `target/gate/spikes/ui/tmp/`.
- They match only where Mesa draws them. On the Mac mini's own GPU, 11,011 and 8,280 of 1.3 million pixels differ, and at egui_kittest's usual tolerance of 0.6 still 14 and 20. That leaves out the pixels that smooth an edge, which egui_kittest passes over at any tolerance. Its comparison alone would miss a change to a smoothed edge, so the test compares the files first (FU-0020). The stored images are the gate's, and a run on a Mac doesn't judge them.
- The button is found by role and name and pressed through the accessibility tree, and so is every Block by its full name.

## Build times and size

| | Mac mini | Gate's container, 4 cores |
| --- | --- | --- |
| Cold | 32 s, release, downloads included | 90 s, debug, with its tests |
| Warm, one file changed | 1.2 s, release | not timed; the tests alone take 6 s |

2,022 lines by hand, tests and shader included, formatted by rustfmt.

What it costs the gate: in CI, which keeps nothing between runs, the check took 4 min 11 s, and later between three and four, where the one before took about two. Building and testing the spike is 1 min 48 s of the 4 min 11 s, and the drivers make the image bigger. The app will bring the same cost back, on every pull request (FU-0019).

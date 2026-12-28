---
id: FU-0165
picked_up_by: ""
status: "open"
---

With a screen reader running, a Function whose two versions have 2,000 steps each and none in common takes 9.7 to 9.9 ms a frame on the Mac mini in the middle and 13.4 ms for 95 of 100 frames, where the limit is 8. Of that 8.5 ms go to the shapes, which include the texts of 4,058 nodes that are made anew in each frame. Without a reader it takes 4.9 ms.

It waits because only crafted code is like that, and the window still answers at 10 ms a frame. Leaving something out of what a reader hears is no way to get under the limit.

What settles it: the texts and places of the nodes are kept from one frame to the next while neither the map nor the camera changes, and `told apart` of the example `zoom` stays under 8 ms on the Mac mini.

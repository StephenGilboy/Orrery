### D-206 How a moved Function is told about where D-183 leaves it open [ENGINEERING 2026-12-30]

1. **On `Before`** a moved Function has its old name wherever the map names it, if the two were compared. Below the map and for a reader it is `function publishPage, moved to publishing`, and of a copy `function shareable_link, most of its code is in shareable_link_with too`. On `After` it is `function publishing, moved from publishPage`, as D-183 has it.
2. **It is never shown in part.** If the old Function can't be taken apart, or the new one, the answer is as for a new one: all steps new, and `not in this version` on `Before`. The words still say where it came from. So it is on `Before` too until the steps are read, since only then is it known.
3. **In a row of the list** that is too narrow for the old name, `moved` stands alone, as for a File (D-181), and `new` for a copy.
4. **When it is worked out.** While a Pull request is opened, for each changed File with a new Function and one in the base, one File after the other. It is in the time of the stage core. A File that is too large to be read, or that can't be read, has no origins. The second writes a warning to the log. The opening goes on.

Adds to D-164, D-171, D-183 and D-89.

*Why:* The steps on `Before` are those of the old Function, so its name has to stand over them. An answer in part would say that nobody knows what changed, while the new Function is known whole. For Polyphony's #565, #538 and #710 the origins took 1 to 4 ms of 156 to 190 in a container, so they needn't wait until someone asks.

*Way back:* The words are in `app`. Without `compared_with` a Function opens as before. Nothing is stored.

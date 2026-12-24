### D-80 The map is one continuous zoom [DECIDED 2026-12-24]

The map is one 3D space that you zoom through without a break: System, Application, Entry point, Function, Type. Each level opens into the next, and a Function opens into its steps, any of which can be another Function. Everything has one place and keeps it. Zooming only opens and closes, and lays nothing out again.

Everything is drawn as a cube that opens, and each step inside a Function as a 3D flowchart symbol that shows what the step does to the data:

| Symbol | Means |
| --- | --- |
| Cube | Do something to a value |
| Diamond | Decide, and go one of two ways |
| Funnel | Filter: many go in, some come out |
| Hexagon | Map: do the same thing to each one |
| Wedge | Reduce: many go in, one comes out |
| Slanted sheet | A Type: what goes in or comes out |
| Double-edged cube | A link to code that has its place somewhere else |
| Cylinder | Something that remembers |

The zoom comes in two milestones, Zoom 1 after 1a and Zoom 2 after 1b (`requirements/product.md`). Until Zoom 1 has passed its gate, the map is Strata with its three Plates, as slice 1a builds it. Score stays the path strip. There is no Town, and nothing on the map is a building. Amends D-01.

*Why:* Your pick. One space in which nothing jumps lets you keep your place, from the whole codebase down to one type. The symbols let you read what a Function does before you read a word, and show small functions making up larger ones. Of the three ways of drawing that were tried on #565, only this one shows without a label that it took out a filter.

*Way back:* Before Zoom 1 is built, only documents change. After it, the plates of slice 1a are in the history. The Scene is a tree (D-61), so either can be drawn from it.

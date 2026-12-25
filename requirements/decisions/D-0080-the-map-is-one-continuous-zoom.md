### D-80 The map is one continuous zoom [DECIDED 2026-12-24]

The map is one 3D space that you zoom through without a break: System, Application, Entry point, Function, Type. Each level opens into the next, and a Function opens into its steps, any of which can be another Function. Everything has one place and keeps it, but for one move: when the Packages of slice 1a are grouped into Applications, they get new places. Zooming only opens and closes, and lays nothing out again. Directories and Files are no levels of the zoom. They stay as the grouping inside an Application and in the labels.

A System, an Application, an Entry point and a Function are cubes that open. Each step inside a Function is a 3D flowchart symbol that shows what the step does to the data:

| Symbol | Means | From |
| --- | --- | --- |
| Cube | Do something to a value, or call another Function | Zoom 1 |
| Diamond | Decide, and go one of two ways | Zoom 1 |
| Funnel | Filter: many go in, some come out | Zoom 1 |
| Hexagon | Map: do the same thing to each one | Zoom 1 |
| Wedge | Reduce: many go in, one comes out | Zoom 1 |
| Slanted sheet | A Type: what goes in or comes out | Zoom 1, and it opens in Zoom 2 |
| Double-edged cube | A link to code that has its place somewhere else | Zoom 2 |
| Cylinder | Something that remembers | Zoom 2 |

The zoom comes in two milestones, Zoom 1 after 1a and Zoom 2 after 1b (`requirements/product.md`). In Zoom 1 a step that calls another Function is drawn, but going from it into that Function waits for Zoom 2, because it takes the call edges of 1b. Until Zoom 1 has passed its gate, the map is Strata with its three Plates, as slice 1a builds it. Score stays the path strip. There is no Town, and nothing on the map is a building. Amends D-01.

*Why:* Your pick. One space in which nothing jumps lets you keep your place, from the whole codebase down to one type. The symbols let you read what a Function does before you read a word, and show small functions making up larger ones. Of the three ways of drawing that were tried on #565, only this one shows without a label that it took out a filter.

*Way back:* Before Zoom 1 is built, only documents change. After it, the plates of slice 1a are in the history. The Scene is a tree (D-61), so either can be drawn from it.

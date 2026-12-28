### D-138 How the zoom looks and moves [ENGINEERING 2026-12-26]

**The view** has one angle and doesn't turn. A step to the right on a floor goes right on screen. A step towards you goes down by 0.8 of its length and left by 0.2 of it, and height goes straight up. Nothing gets smaller with distance.

**Colours**

| What | Colour |
| --- | --- |
| Application, and its floor | `#4A7AC4`, `#182C4C` |
| File, and its floor | `#D6E0EC`, `#344052` |
| Function, and its floor | `#2A9D8F`, `#12383C` |
| What goes in and out | `#9B82DC` |
| Cube, diamond | `#6880A0`, `#D66CA0` |
| Funnel, hexagon, wedge | `#54B8E2` |
| A change | `#FF8A3D` |

A side is the same colour at 0.72 or 0.56. Shapes and signs differ too, so no colour is needed to tell two things apart. A File of tests has a tick on its sheet and one of the paper trail a `¶`, where one of code has lines.

**What the Pull request changed** has a pin, and so has everything that holds it. In the pin's head stands the number of its Step. If there are several, it is the current Step's, and otherwise the lowest. In the current Step the head is filled, in another it is a ring, and it is grey if every change of the current Step in there is one that you left out. What has changed code also has an orange outline; a change to a doc comment alone, to tests or to paper trail has only the pin. What isn't in the Commit that is shown is a dashed outline at its place.

**Opening.** A thing opens as it gets larger on screen: its floor begins to show when it has 34% of the size it has when you are in it, and is all there at 74%. You are in the deepest open thing that is under the middle of the view. Above the map stands the way there, such as `Polyphony › Counterpoint › calls.rs`, and each part of it is a button.

**Moving**

| You do | The map does |
| --- | --- |
| Click a thing that opens | Goes in |
| Click a step without steps inside, or what goes in or out | Selects it |
| Drag, or two fingers | Moves |
| Wheel or pinch | Zooms around the pointer |
| Arrows | Select the nearest thing that way on the floor you are on |
| Return | Goes into the selected thing |
| Escape | Goes out one level, and selects what you came from |
| `+`, `−`, `0` | Zoom in, zoom out, the whole System |
| `B` | Before or after, also as two buttons |
| Space | On a changed Function of the current Step: leaves its change out, or takes it in again (D-73). On anything else it does nothing |

Two fingers on a trackpad move and a mouse wheel zooms, if the two can be told apart; if not, both zoom, and dragging moves.

**The pane beside the map** follows when you go into something: by a click, Return, Escape, a button of the way there, or a View of Claude's (D-139). It shows the lines of a File or a Function of the current Step in the diff, and the source of any other Function (APP-0022). Dragging and zooming don't change it, and neither does selecting.

**A move** follows the path of van Wijk and Nuij (2003): out far enough to see both ends, then in. It takes 0.35 to 2.2 seconds by its length. A press, a key or the wheel during it ends it where it is and does what it always does. If macOS says to reduce motion, the map is there at once.

**Names** are level, under their thing and never on another. The selected thing's name comes first, then the one under the pointer, then what has a pin, then the rest. Letters are 13 high, or as low as 10 where a name fits only then. A name that has no room at 10 is left out. A File's is on one line and may lose its end; others have up to three. The full name is shown when the pointer rests on the thing, and for the selected one always.

**Inside a Function** arrows lead from each step to the next one in the order of the code, and from the last to what comes out. The lines of what is used are drawn for the step that is selected or under the pointer, and not for all.

Takes the place of D-54, D-85, D-86, D-111 and D-116 for the map once Strata goes, and of the look that D-73 gives a hidden change on the map. What D-111 and D-117 say of the way from the map to the diff stays, but going in takes the place of selecting, and neither a click nor Return moves the Marker.

*Why:* It is the trial that Stephen liked. A fixed angle keeps names level and every thing the same way up, and a drag is then free to move the map, which FU-0086 asks for. The pin has the number of the Step, so one sign does what a number, a dot, a fill and four words did.

**Not seen by Stephen yet:** the number in the pin, the ring, the tick and the `¶`. He gets a picture before they are built (APP-0019).

*Way back:* Constants and one module each in the app. Nothing is stored.

**Amended by D-174** (2026-12-28): inside a Function, what changed itself has the outline alone, and a pin stands for a change inside a step or in what it uses.

**Amended by D-186** (2026-12-28): a cube that calls code elsewhere has another colour.

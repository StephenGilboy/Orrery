---
id: FU-0074
picked_up_by: "APP-0005"
status: "open"
---

The Understood button marks the Step that the Marker is on when the click is drawn (`buttons` in `crates/app/src/panels/steps.rs`), and not the one you were looking at when you pressed. The Narrator can move the Marker in between, over the socket. Then a Step you haven't read is marked, or loses its mark. You would see it and could take it back. Claude can't set Understood itself, but a File that steers it could bring this about. It begins to matter with APP-0005, because until then nothing but your own keys and clicks moves the Marker in the window.

What would settle it: the press keeps the number of the Step that was on screen, as last drawn before it, and whether it was to set or to clear. The command names that Step. If the Marker is on another one when the click ends, nothing is marked and you press again. The same goes for the keyboard, where the press is the click, and for a press through the accessibility tree.

Nothing is needed from the Service: `SetUnderstood` and `ClearUnderstood` carry the Step's number already, and each command names its Pull request (D-53). So it is APP-0005's and not SVC-0006's.

Found by the code review of MCP-0001's third pull request, by reading the code. Nobody has tried it in a running window.

---
id: FU-0068
picked_up_by: "APP-0005"
status: "open"
---

The window's shell (APP-0004) numbers its asks and goes by these numbers when an answer comes late (D-97). The service has numbers of its own (D-92), which it gives when a call starts. Both agree only if the opening of a Repository, the opening of a Pull request and a call off start in the service in the order the window asked for them. Otherwise the window can show one Repository while the service has another open.

Each opening needs a thread of its own, because one can block for good. Two threads can start in either order. What would settle it: one thread takes the asks in turn, and the service gives out the number of an opening apart from doing it, so that this thread takes the number and another one opens. `open_pull_request` copies the open Repository under the same lock as it takes the number, and the two have to stay together. That is a change in `crates/service/src/api/commands`. It can wait for the disk for up to five seconds, so the window's own thread can't do it.

The service's half is done (SVC-0006, D-104): `Service::start_repository` and `start_pull_request` take the number, and `run` on what they give does the work, on any thread. A start that is refused (`NoRepository`) has nothing to run.

What the thread does that takes the asks is in the notes of APP-0005 (D-101), and one of its acceptance lines holds the order. This follow-up is done only when both stories are.

Two more things that APP-0005 wants need `crates/app/src/shell`: reopening the last Pull request without the list in between, and Return on a Files Block, which `Strata::show` gives back and the shell passes over. That path is in APP-0005.

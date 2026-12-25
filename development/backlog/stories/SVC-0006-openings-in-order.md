---
id: SVC-0006
context: service
epic: SVC
title: Openings in the order they were asked for
status: done
type: shell
wave: 8
branch: story/SVC-0006-openings-in-order
model_tier: mid
paths:
  - "crates/service/src/api/commands/**"
  - crates/service/tests/commands.rs
depends_on: [SVC-0004]
decisions: [D-53, D-92, D-97, D-101, D-104]
blocked_by_oq: []
acceptance:
  - "Starting an open of a Repository or a Pull request returns before any of its work; what it gives can be run on another thread, and running it gives what the open in one call gives today, a typed error too"
  - "Two Repositories, or two Pull requests, started one after the other and run in the opposite order leave the second one open, and the first one says CalledOff"
  - "With a Repository open, another Repository and then a Pull request are started: the Repository says CalledOff and the Pull request opens, in whichever order they are run"
  - "With a Repository open, a Pull request and then another Repository are started: both open if the Pull request is run first, and the Pull request says CalledOff if the Repository is"
  - "A Pull request that is started with no Repository open is refused at the start with NoRepository; it drops nothing, writes one refused line as today and doesn't tell the listener"
  - "A call off drops an open that has started and isn't run yet, and none that starts after it"
  - "An open that is started and never run shows and stores nothing, writes no line to the log and doesn't tell the listener; a Pull request still drops what started before it, and the next open works"
  - "Each open that is run writes one line to the log, with the time since it was started, and tells the listener once if it was accepted; the two opens in one call are still there, and their tests pass as they are"
tasks:
  - "Start and run, for a Repository"
  - "The same for a Pull request"
---

## Intent
What you asked for last is what the service has open in the end, however the threads that do the work are scheduled. So the window and the service never disagree about what is open.

## Interface
Each of the two opens comes in two halves: one that starts it, takes its number and gives back a value, and one that uses that value up and does the work. `open_repository` and `open_pull_request` do both in one call, as today. The rules on which open drops which are those of D-92, and a number counts from the start.

```rust
impl Service {
    pub fn start_repository(&self, checkout: &Path) -> StartedRepository;
    pub fn start_pull_request(&self, head: &CommitId) -> Result<StartedPullRequest, OpenPullRequestError>;
}
impl StartedRepository  { pub fn run(self) -> Result<(), OpenRepositoryError>; }
impl StartedPullRequest { pub fn run(self) -> Result<PullRequestState, OpenPullRequestError>; }
```

## Notes
- It picks up FU-0068. Two threads can begin in either order, so an open that takes its number on its own thread can get it in the wrong order.
- For a Pull request, the number and the copy of the open Repository are taken under one lock today, and have to stay together. So it opens in the Repository that was open when it started.
- A start holds no lock while a Repository is looked at. It can wait for the lock of whoever stores something, which can take up to five seconds on a slow disk, so the window's own thread can't do it. That a thread takes the asks in turn is for APP-0005.
- What a dropped open does until it ends doesn't change (FU-0015, FU-0029).

## Out of scope
The thread that takes the window's asks, and everything else in `crates/app` (APP-0005). Ending an open that hangs.

---
id: FU-0171
picked_up_by: ""
status: "open"
---

The walk through a value (D-184) has no real values. The first trial had them, from a run of Polyphony's own tests with a line put after each statement of `publishing`. Stephen liked that trial, and asked at the third walk whether one could “isolate it and test the changes our self without firing up the entire application”.

What it took, once, in a cloud container: about 1 minute to fetch a tool, 30 seconds to build Polyphony's Rust for the tests, 3 seconds for the test. The line after each statement was written by hand.

What it would show: one real example, such as the question that the Owner reads and the list before and after. A fresh agent found nothing in its answers wrong without that.

The risks: it runs code of the pull request, and its build scripts and dependencies, with the rights of whoever runs it. Today Orrery starts nothing from a Repository (D-03, D-35). It needs a sandbox without network and without the user's files (open question 12, which is Stephen's). It depends on a test that calls the function at all, and on test data that can be shown.

What settles it: Stephen's answer to whether the walk without values is enough. If it isn't, this comes forward from milestone 3 as an option with these risks. A middle way is that Claude runs a test itself, where it is allowed to, and hands in the values as its own. Then Orrery runs nothing, and has to say that it can't vouch for them.

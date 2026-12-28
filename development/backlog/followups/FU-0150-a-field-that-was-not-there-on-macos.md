---
id: FU-0150
picked_up_by: "APP-0022, APP-0027"
status: "open"
---

`whatever_you_open_and_call_off_the_last_one_is_open_at_the_end` in `crates/app/tests/walkthrough.rs` failed once in CI's macOS job, on Dec 28, 2026, on `main` at c73e5122 (run 52225662023). The other 21 tests of that file passed. It stopped in `type_in`, at line 978: the test wanted to write a number, and the window had no text field.

The test opens a Pull request and calls it off, twenty times, and writes a number each time. The log doesn't say in which round it was. The same job was green on the head of #220, which has the same code. So it looks like a matter of timing, in the test or in the window, but nobody has seen it again or looked for the cause.

It waits because it was seen once. What settles it: the next builder at the window runs this test many times over on a Mac. If the field is missing there for longer than it takes to draw a frame, the window is to be repaired. If not, the test has to wait for the field.

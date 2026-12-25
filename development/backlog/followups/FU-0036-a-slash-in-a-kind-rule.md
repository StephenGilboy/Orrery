---
id: FU-0036
picked_up_by: ""
status: "open"
---

A Kind rule for the end of a File's name looks at the end of the whole path (CORE-0002). With a `/` in its text it looks past the name: `docs/a.md` matches `x/docs/a.md`. A rule for a segment with a `/` in it never matches. No built-in rule has one. The story that lets you edit the rules (D-48) should refuse a `/` in a rule, or say what it means.

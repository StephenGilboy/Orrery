---
id: FU-0048
picked_up_by: ""
status: "open"
---

The code review of IDX-0002 compared `pnpm-workspace.yaml` with pnpm 10.28.0. Three spellings that pnpm accepts lose their members here:

- A list in brackets over several lines, with every entry in quotes and its `]` at the start of a line: `packages: [`, then `  "web",`, then `]`. With an indented entry that has no quotes it is read, so test it with quotes. YAML 1.2 forbids it and the parser refuses the file, so there is a problem, “it does not parse”, and none of its members. A real Repository may well have this one.
- An alias as the key, `*p : [web]`.
- A merge, `<<: *b`, that brings `packages` in.

The last two give no member and no problem, so nothing says why. It waits because no Repository that Orrery opens has any of them. The first Repository that does settles it: read the first spelling, and give the other two a problem at least.

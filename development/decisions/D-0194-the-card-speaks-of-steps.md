### D-194 The card speaks of steps [ENGINEERING 2026-12-29]

Where a value isn't used, the card of D-184 and D-190 says so of the steps, and not of the code:

| Before | Now |
| --- | --- |
| `Nothing after this uses slug by name.` | `No step after this uses slug by name.` |
| `Nothing in this version uses gate.` | `No step in this version uses gate.` |
| `Nothing in here uses slug.` | `No step in here uses slug.` |
| `doesn't use slug`, at a decision that you clicked | `no step in it uses slug` |

At any other step that you clicked `doesn't use slug` stays.

It amends D-184 and D-190.

*Why:* `return slug`, or `return { ok: true, slug }`, is no step (D-119), so the old words were untrue for a value that is only given back. A reviewer found it. What a Function gives back could be followed too, once the Indexers say which names stand in it (FU-0182).

*Way back:* Words in one module of `app`.

**Amended by D-195** (2026-12-29): a loop that you clicked speaks of its steps too.

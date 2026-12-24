### D-62 The buildable piece is a Part [ENGINEERING 2026-12-24]

A member of a Cargo or pnpm workspace, and the Repository root, is a Part. System means everything the Repository builds, as one whole. Decisions up to D-60, `requirements/` and `development/plan.md` were written before this: where they say System, read Part. In the code the type is `Part` and the module that finds them is `parts`. Which folders count, and how they are named and placed, stays as D-24, D-25, D-46, D-51 and D-61 say. Amends only the word in them.

*Why:* Stephen chose on Dec 24, 2026 that System means the whole codebase, which is how the word is used in talking about the map, and the Glossary is one name per concept for Stephen, the stories and the code. Only an empty module of the `index` crate had the old word, and it is renamed with this decision; later every crate would have used it. Merged decisions are not edited, so this entry says how to read them. The wording in `requirements/` is Stephen's to change and goes there on its own.

*Way back:* None is cheap once CORE-0001 has merged.

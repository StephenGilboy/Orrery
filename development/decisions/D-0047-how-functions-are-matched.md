### D-47 How Functions are matched [ENGINEERING 2026-12-23]

Within a File, Functions are matched between base and head by qualified name. For a renamed File, the old path and the new one count as the same File. A Function in both with no changed line has no Function change. When several parts changed, signature wins over body, and body over doc only. Removed lines count against the base Function that held them, and added lines against the head Function. A Function that has a body and is written on one line has no signature, so any change to it is a body change. A method in `impl Trait for Type` is named `<Type as Trait>::method`.

*Why:* Matched by path and name alone, one small edit in a renamed File would show every Function in it as removed and added. A renamed or moved Function still shows as one removed and one added, until open question 7 is answered. Without the trait in the name, Display's `fmt` and Debug's would be told apart only by their order in the File. Of 50 one-line TypeScript Functions that changed in 400 Commits of Polyphony, 30 changed only after the arrow or the brace, so body is right more often. Telling the two apart is FU-0006.

*Way back:* Open question 7 may add a finer match.

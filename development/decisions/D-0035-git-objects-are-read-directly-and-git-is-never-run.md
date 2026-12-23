### D-35 Git objects are read directly, and git is never run [ENGINEERING 2026-12-23]

The git crate reads a Repository’s objects directly with gitoxide. It never runs git, and never a filter, hook, external diff or credential helper that the Repository names.

*Why:* A checkout’s own configuration can name programs to run. Reading objects directly keeps D-03 true for git as well as for indexing.

*Way back:* Not one to reverse.

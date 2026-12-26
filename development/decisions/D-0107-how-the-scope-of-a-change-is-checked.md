### D-107 How the scope of a change is checked [ENGINEERING 2026-12-26]

`development/scripts/changed-scope.py` judges a list of changed paths against one story, as its caller hands it in, and looks at nothing else. It applies the list of D-39 and D-60. An entry of a story's `paths:` is a file or a folder, `folder/**`, and names no other glob; the backlog lint refuses another form, since a story can't be mended once it is frozen. Upper and lower case count.

It fails closed. A name with a glob character, a backslash or a character that can't be printed is refused, also inside the story's paths. So is `readiness.md` when its two versions weren't handed in. The workspace `Cargo.toml` then counts as an owner path. An empty or cut list is bad usage and never a pass.

Owner paths are listed and don't make it fail: they are Stephen's to merge, not wrong. The scoreboard reads the same list, from `development/scripts/lib/repo_paths.py`. There, case doesn't count.

*Why:* Polyphony's check has the same reasons and a glob matcher that no story here needs. The scoreboard's own list of owner paths had already missed D-69. Judged by these rules, 72 of the 82 pull requests of stories merged so far would have passed, and the other ten each changed something their story, as approved, didn't name.

*Way back:* Name a file in the story's `paths:` to let it in. Port Polyphony's matcher once a story needs a glob.

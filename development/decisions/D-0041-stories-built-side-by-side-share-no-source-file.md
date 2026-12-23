### D-41 Stories built side by side share no source file [ENGINEERING 2026-12-23]

PLAT-0001 creates every module as a folder with its `mod.rs`, and declares it in the crate's `lib.rs`, so no later story edits a `lib.rs`. To the modules named in the plan it adds `git`: `repo`, `commits`, `changes`, `fixtures`; `core/change`: `kinds`, `functions`, `lines`; `service`: `folder`; `service/api`: `commands`, `queries`; and `app`: `look`, for the fonts and colours that two stories need. A story's tests are files named for its module. Errors are one `thiserror` enum per module, not per crate as D-38's standards said; the implementer brief is changed to match. A crate's `Cargo.toml`, the workspace `Cargo.toml` and `Cargo.lock` are the only files two stories in flight may both change: the second to merge takes `main` in and lets Cargo resolve again. `git::fixtures` is built only under the feature `fixtures`, and writes small Repositories with gitoxide, since tests may not start git either.

*Why:* CORE-0002 and CORE-0006 both named `change/`, and the three GIT drafts all named `crates/git/`. They sit in the same wave, so two builders would have edited the same files.

*Way back:* Order the two stories with `depends_on`.

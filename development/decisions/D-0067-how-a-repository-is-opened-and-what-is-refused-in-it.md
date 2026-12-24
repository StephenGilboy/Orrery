### D-67 How a Repository is opened, and what is refused in it [ENGINEERING 2026-12-24]

The `git` crate uses gitoxide's `gix` without its default features, so that the code that runs filters, text conversions and credential helpers is not compiled in. No story turns on `attributes`, `blob-diff`, `command` or `credentials`, in `gix` or in the crates below it. For the Diff that leaves `gix-imara-diff`, which holds the diff and the slider heuristics of D-58 and nothing else.

A Repository is opened isolated and with reduced trust, whatever the owner of its files is: no other config and no environment variable is read, and its own config is not trusted. A checkout is a folder that has a `.git` itself, unless its config, or its `config.worktree` where that counts, says it is bare. A linked worktree of a bare repository is one. An error about a config never quotes it, since it may hold a password.

Every object that is read is compared with its id, and another one is `Damaged`. gix can't tell some damage from absence, such as an empty index of a pack; then the object is missing. Replacements (`git replace`) are ignored. No object over 512 MiB is unpacked.

A listing of a Commit may take 128,000,000 bytes, for the trees it reads, each time it reads one, the paths it makes and the problems it names. Over that it is `TreeTooLarge`. An entry with a path that is no `RepoPath`, with a `/` in its name or with the path of an earlier entry is left out and named as a problem.

A short id is looked for among Commits only, so a blob or a tree with the same first characters doesn't make it ambiguous. An object that shares it and can't be read is `Damaged`, since it could be the Commit that is meant; one that says it is something else and is over 2 MB is passed over unread. A Commit that isn't there is `UnknownCommit`, or `MissingObject` when a whole id is asked for in a shallow clone.

*Why:* The cache is keyed by blob id and never reads a blob again (D-13), so an id must always mean its own bytes. gix 0.91.0 returns the first part of a loose object whose header says too little, and git's replacements swap one blob for another. Trees that name each other can hold billions of Files in 5 KB. Linux needs about 10 MB of the budget, by estimate, and Polyphony 0.4 MB. Git stores nothing over 512 MiB as a delta, so no smaller File can need such an object. In Polyphony 43% of the Commits share four characters with some object and 4% with another Commit, and git itself takes the one Commit when it is asked for one.

*Way back:* Each limit is one constant. Another library stays behind the same functions, since no type of gix leaves the crate.

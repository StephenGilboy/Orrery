---
id: FU-0047
picked_up_by: "SVC-0002"
status: "done: SVC-0002, D-88"
---

`find_packages` is handed every manifest of a Commit at once, each up to 2 MB. A tree can name one blob at thousands of paths, so a small Repository can ask for far more memory than there is, or keep an open busy: a `Cargo.toml` of 2 MB made for it takes over a second and over 1.1 GB for a moment (D-87).

So whoever reads the manifests needs a limit on their bytes in all, says what happens to the ones past it, and tests it at its border. A manifest without bytes is a named problem already, so handing over the rest without theirs would do. Polyphony has 41 manifests, all of them small.

What comes back is held as well. Each problem has the path of its manifest, and there can be one for each reason. 1,000 manifests with six mistakes each, below a path of 100,000 bytes, gave 6,000 problems and took 672 MB. The limit on a listing (D-67) bounds that, and one on the manifests' bytes would not, so whoever keeps the problems needs to look at their size too.

Time has a case of its own: 301 workspace files, one inside the other, that all name the same 100,000 folders took 26 to 33 s in a release build, with manifests of 1.3 MB in all. Only the limit on a listing bounds that.

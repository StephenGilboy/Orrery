---
id: FU-0047
picked_up_by: "SVC-0002"
status: "open"
---

`find_packages` is handed every manifest of a Commit at once, each up to 2 MB. A tree can name one blob at thousands of paths, so a small Repository can ask for far more memory than there is, or keep an open busy: a `Cargo.toml` of 2 MB made for it takes over a second and over 1.1 GB for a moment (D-87).

So whoever reads the manifests needs a limit on their bytes in all, says what happens to the ones past it, and tests it at its border. A manifest without bytes is a named problem already, so handing over the rest without theirs would do. Polyphony has 41 manifests, all of them small.
